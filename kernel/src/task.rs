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
    syscall,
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
    // 简单调试
    uartputc_sync(b'S');
    uartputc_sync(b'3');
    uartputc_sync(b'\n');
    
    // 使用 syscall 模块中的关机函数
    syscall::shutdown();
}
