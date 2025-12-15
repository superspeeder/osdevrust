// Multiboot 2 parsing
#[link(name = "entry")]
unsafe extern "C" {
    pub fn get_mb2_magic() -> u32;
    pub fn get_mb2_addr() -> u64;
}

#[inline]
pub fn check_bootloader_magic() -> bool {
    unsafe { get_mb2_magic() == 0x36D76289 }
}
