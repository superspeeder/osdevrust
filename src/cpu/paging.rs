use x86_64::structures::paging::{MappedPageTable, PageTable};

#[link(name = "entry")]
unsafe extern "C" {
    pub fn get_pml4t_addr() -> *mut PageTable;
}

#[inline]
pub fn get_level_4_table() -> &'static mut PageTable {
    unsafe { &mut *get_pml4t_addr() }
}

