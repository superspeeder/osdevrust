#![feature(abi_x86_interrupt)]
#![feature(core_intrinsics)]
#![no_std]
#![no_main]
#![allow(bad_asm_style)]
#![allow(static_mut_refs)]
#![allow(internal_features)] // required since we don't have a standard library

mod header;

pub mod cpu;
pub mod drivers;
pub mod log;
pub mod multiboot2;
pub mod status;
pub mod vga;

use crate::drivers::serial::SerialPort::COM1;
use crate::log::init_serial_log;
use crate::status::{STATUS, Status, StatusFlags, VgaMode};
use core::intrinsics::volatile_set_memory;
use core::panic::PanicInfo;

static HELLO: &[u8] = b"Hello World!";

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main() -> ! {
    unsafe { volatile_set_memory(&mut STATUS, 0, size_of::<Status>()) };
    vga::text::init();
    cpu::interrupts::setup_interrupts();

    init_serial_log();
    COM1.write_string("Hello!\n");

    vga::text::write_text_centered(
        "Hello, world!",
        vga::text::color(vga::text::YELLOW, vga::text::BLACK),
    );

    loop {}
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    if let Some(msg) = info.message().as_str() {
        unsafe {
            if STATUS.flags.contains(StatusFlags::COM1_INIT) {
                COM1.write_string("[PANIC] ");
                COM1.write_string(msg);
                COM1.write_byte('\n' as u8);
            }

            if STATUS.vga_mode == VgaMode::Text {
                vga::text::fill(' ', 0x4f);
                vga::text::write_text_centered(msg, 0x4f);
            }
        }
    }

    loop {}
}
