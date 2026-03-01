pub mod context;
pub mod cpu;
pub mod id;
pub mod pcb;
mod swtch;
pub mod tcb;
pub mod trap;

use crate::{
    console::uart::uartputc_sync,
    riscv::device::{intr_off, intr_on},
    sync::spinmutex::Mutex,
    syscall::shutdown,
    task::{
        cpu::curr_cpu,
        pcb::{PROCS, ProcState, USER_INIT, curr_proc},
    },
};

pub fn userinit() {
    use crate::task::pcb::USER_INIT;
    // USER_INIT is created in pcb.rs, just ensure it's initialized
    let _ = &*USER_INIT;
}

pub fn scheduler() -> ! {
    // 极简调试：确认调度器运行
    uartputc_sync(b'S');
    uartputc_sync(b'2');
    uartputc_sync(b'\n');
    
    // 直接关机，不检查进程
    uartputc_sync(b'G');
    uartputc_sync(b'\n');
    
    // 使用 main.rs 中的关机机制
    const VIRT_TEST: usize = 0x100000;
    unsafe {
        // 写入退出码 0 | 0x5555
        core::ptr::write_volatile(VIRT_TEST as *mut u32, 0x5555);
        // 内存屏障
        core::arch::asm!("fence.i");
        core::arch::asm!("fence");
        // 额外尝试
        core::ptr::write_volatile(VIRT_TEST as *mut u32, 0x7777);
    }
    
    // 无限等待
    loop {
        unsafe { core::arch::asm!("wfi") };
    }
}
