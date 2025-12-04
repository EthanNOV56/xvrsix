pub mod context;
pub mod cpu;
pub mod proc;
pub mod trap;

#[inline(always)]
pub fn scheduler() -> ! {
    loop {
        unsafe {
            core::arch::asm!("wfi");
        }
    }
}
