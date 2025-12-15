use crate::drivers::serial::SerialPort::COM1;
use crate::status::{STATUS, StatusFlags};

pub fn init_serial_log() {
    if !COM1.standard_init() {
        panic!("Failed to initialize COM1 for serial logging!");
    }
    unsafe {
        STATUS.flags |= StatusFlags::COM1_INIT;
    }
}
