use bitflags::bitflags;
use x86_64::instructions::port::{PortRead, PortWrite};

#[repr(u16)]
#[derive(Copy, Clone)]
pub enum SerialPort {
    COM1 = 0x3F8,
    COM2 = 0x2F8,
    COM3 = 0x3E8,
    COM4 = 0x2E8,
    COM5 = 0x5F8,
    COM6 = 0x4F8,
    COM7 = 0x5E8,
    COM8 = 0x4E8,
}

#[repr(u8)]
#[derive(Copy, Clone)]
pub enum InterruptTriggerLevel {
    Level1Byte = 0b00,
    Level4Bytes = 0b01,
    Level8Bytes = 0b10,
    Level14Bytes = 0b11,
}

#[repr(u8)]
#[derive(Copy, Clone)]
pub enum InterruptState {
    ModemStatus = 0b00,
    TransmitterHoldingRegisterEmpty = 0b01,
    ReceivedDataAvailable = 0b10,
    ReceiverLineStatus = 0b11,
}

#[repr(u8)]
#[derive(Copy, Clone)]
pub enum FifoBufferState {
    NoFifo = 0b00,
    FifoEnabledButUnusable = 0b01,
    FifoEnabled = 0b10,
}

bitflags! {
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub struct LineStatusFlags: u8 {
        const DataReady = 0b0000_0001;
        const OverrunError = 0b0000_0010;
        const ParityError = 0b0000_0100;
        const FramingError = 0b0000_1000;
        const BreakIndicator = 0b0001_0000;
        const TransmitterHoldingRegisterEmpty = 0b0010_0000;
        const TransmitterEmpty = 0b0100_0000;
        const ImpendingError = 0b1000_0000;
    }
}

bitflags! {
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub struct ModemStatusFlags: u8 {
        const DeltaClearToSend = 0b0000_0001;
        const DeltaDataSetReady = 0b0000_0010;
        const TrailingEdgeOfRingIndicator = 0b0000_0100;
        const DeltaDataCarrierDetect = 0b0000_1000;
        const ClearToSend = 0b0001_0000;
        const DataSetReady = 0b0010_0000;
        const RingIndicator = 0b0100_0000;
        const DataCarrierDetect = 0b1000_0000;
    }
}

pub const STANDARD_BAUD: u32 = 115200;

impl SerialPort {
    #[inline]
    fn read_io_port(&self, port_offset: u16) -> u8 {
        unsafe { u8::read_from_port(*self as u16 + port_offset) }
    }

    #[inline]
    fn write_io_port(&self, port_offset: u16, value: u8) {
        unsafe { u8::write_to_port(*self as u16 + port_offset, value) }
    }

    pub fn read_byte(&self) -> u8 {
        while !self.get_line_status().contains(LineStatusFlags::DataReady) {}
        self.read_io_port(0)
    }

    pub fn write_byte(&self, value: u8) {
        while !self
            .get_line_status()
            .contains(LineStatusFlags::TransmitterHoldingRegisterEmpty)
        {}
        self.write_io_port(0, value);
    }

    pub fn disable_interrupts(&self) {
        self.write_io_port(1, 0);
    }

    pub fn set_dlab(&self) {
        self.write_io_port(3, 0x80);
    }

    pub fn set_8n1(&self) {
        self.write_io_port(3, 0x03);
    }

    pub fn set_baud_divisor(&self, divisor: u16) {
        self.set_dlab();
        self.write_io_port(0, (divisor & 0xff) as u8);
        self.write_io_port(1, ((divisor >> 8) & 0xff) as u8);
        self.set_8n1();
    }

    pub fn set_fifo(
        &self,
        interrupt_trigger_level: InterruptTriggerLevel,
        dma_mode: bool,
        clear_transmit: bool,
        clear_receive: bool,
        enable: bool,
    ) {
        self.write_io_port(
            2,
            ((interrupt_trigger_level as u8) << 6)
                | ((dma_mode as u8) << 3)
                | ((clear_transmit as u8) << 2)
                | ((clear_receive as u8) << 3)
                | (enable as u8),
        );
    }

    pub fn is_interrupt_pending(&self) -> bool {
        !(self.read_io_port(2) & 0b1 == 0b1)
    }

    pub fn get_fifo_buffer_state(&self) -> FifoBufferState {
        unsafe { core::mem::transmute::<_, FifoBufferState>(self.read_io_port(2) >> 6) }
    }

    pub fn is_timeout_interrupt_pending(&self) -> bool {
        self.read_io_port(2) & 0b1000 == 0b1000
    }

    pub fn get_interrupt_state(&self) -> InterruptState {
        unsafe { core::mem::transmute(self.read_io_port(2) >> 2) }
    }

    pub fn set_modem_control(
        &self,
        data_terminal_ready: bool,
        request_to_send: bool,
        out1: bool,
        out2: bool,
        loopback: bool,
    ) {
        self.write_io_port(
            4,
            (data_terminal_ready as u8)
                | ((request_to_send as u8) << 1)
                | ((out1 as u8) << 2)
                | ((out2 as u8) << 3)
                | ((loopback as u8) << 4),
        );
    }

    pub fn get_line_status(&self) -> LineStatusFlags {
        LineStatusFlags::from_bits_truncate(self.read_io_port(5))
    }

    pub fn get_modem_status(&self) -> ModemStatusFlags {
        ModemStatusFlags::from_bits_truncate(self.read_io_port(6))
    }

    pub fn standard_init(&self) -> bool {
        self.disable_interrupts();
        self.set_baud_divisor(3);
        self.set_fifo(InterruptTriggerLevel::Level14Bytes, false, true, true, true);
        self.set_modem_control(false, true, true, true, true);

        self.write_io_port(0, 0xAE);
        if self.read_io_port(0) != 0xAE {
            // byte read from loopback is not the same as the written byte, indicates a faulty port.
            return false;
        }

        self.set_modem_control(true, true, true, true, false);
        true
    }

    pub fn write_string(&self, string: &str) {
        for c in string.bytes() {
            self.write_byte(c);
        }
    }
}
