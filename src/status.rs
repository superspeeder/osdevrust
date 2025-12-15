use bitflags::bitflags;

bitflags! {
    pub struct StatusFlags : u64 {
        const COM1_INIT = 1 << 0;
        const INTERUPTS_AVAILABLE = 1 << 1;
    }
}

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Default)]
pub enum VgaMode {
    #[default]
    Text = 0,
}

pub struct Status {
    pub flags: StatusFlags,
    pub vga_mode: VgaMode,
}

pub static mut STATUS: Status = Status { flags: StatusFlags::empty(), vga_mode: VgaMode::Text };
