use x86_64::instructions::{hlt, interrupts};
use x86_64::instructions::interrupts::software_interrupt;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode};
use crate::status::{StatusFlags, STATUS};

pub static mut IDT: InterruptDescriptorTable = InterruptDescriptorTable::new();

extern "x86-interrupt" fn page_fault_handler(frame: InterruptStackFrame, error_code: PageFaultErrorCode) {
    hlt();
}


extern "x86-interrupt" fn gpf_handler(frame: InterruptStackFrame, error_code: u64) {
    hlt();
}

extern "x86-interrupt" fn generic_exception_handler(frame: InterruptStackFrame, error_code: u64) {
    hlt();
}

extern "x86-interrupt" fn generic_isr_handler(frame: InterruptStackFrame) {
    hlt();
}

extern "x86-interrupt" fn double_fault_handler(frame: InterruptStackFrame, error_code: u64) -> ! {
    loop {
        hlt();
    }
}

extern "x86-interrupt" fn machine_check_handler(frame: InterruptStackFrame) -> ! {
    loop {
        hlt();
    }
}


pub fn setup_interrupts() {
    unsafe {
        IDT.divide_error.set_handler_fn(generic_isr_handler);
        IDT.debug.set_handler_fn(generic_isr_handler);
        IDT.non_maskable_interrupt.set_handler_fn(generic_isr_handler);
        IDT.breakpoint.set_handler_fn(generic_isr_handler);
        IDT.overflow.set_handler_fn(generic_isr_handler);
        IDT.bound_range_exceeded.set_handler_fn(generic_isr_handler);
        IDT.invalid_opcode.set_handler_fn(generic_isr_handler);
        IDT.device_not_available.set_handler_fn(generic_isr_handler);
        IDT.double_fault.set_handler_fn(double_fault_handler);
        IDT.invalid_tss.set_handler_fn(generic_exception_handler);
        IDT.segment_not_present.set_handler_fn(generic_exception_handler);
        IDT.stack_segment_fault.set_handler_fn(generic_exception_handler);
        IDT.general_protection_fault.set_handler_fn(gpf_handler);
        IDT.page_fault.set_handler_fn(page_fault_handler);
        IDT.x87_floating_point.set_handler_fn(generic_isr_handler);
        IDT.alignment_check.set_handler_fn(generic_exception_handler);
        IDT.machine_check.set_handler_fn(machine_check_handler);
        IDT.simd_floating_point.set_handler_fn(generic_isr_handler);
        IDT.virtualization.set_handler_fn(generic_isr_handler);
        IDT.cp_protection_exception.set_handler_fn(generic_exception_handler);
        IDT.hv_injection_exception.set_handler_fn(generic_isr_handler);
        IDT.vmm_communication_exception.set_handler_fn(generic_exception_handler);
        IDT.security_exception.set_handler_fn(generic_exception_handler);
        IDT.load();
        interrupts::enable();
        STATUS.flags |= StatusFlags::INTERUPTS_AVAILABLE;
    }
}