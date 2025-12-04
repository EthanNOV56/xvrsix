#![no_std]
#![no_main]

use kernel::sbi::shutdown;

core::arch::global_asm!(include_str!("entry.asm"));

fn zero_bss() {
    // Defined in kernel.ld
    unsafe extern "C" {
        static mut sbss: u8;
        static mut ebss: u8;
    }
    unsafe {
        core::ptr::write_bytes(
            &raw mut sbss,
            0,
            (&raw mut ebss as *mut u8).offset_from(&raw mut sbss) as usize,
        );
    }
}

#[unsafe(no_mangle)]
pub fn rust_main() -> ! {
    zero_bss();
    println!("[kernel] Hello, xvrsix!");
    shutdown();
}
