pub mod context;
pub mod cpu;
pub mod id;
pub mod pcb;
mod swtch;
pub mod tcb;
pub mod trap;

use crate::{
    riscv::device::{intr_off, intr_on},
    sync::spinmutex::Mutex,
    syscall::shutdown,
    task::{
        cpu::curr_cpu,
        pcb::{PROCS, ProcState, USER_INIT, curr_proc},
    },
};

pub fn userinit() {
    let _ = *USER_INIT;
}

pub fn scheduler() -> ! {
    let mut c = curr_cpu().lock();
    loop {
        // The most recent process to run may have had interrupts
        // turned off; enable them to avoid a deadlock if all
        // processes are waiting. Then turn them back off
        // to avoid a possible race between an interrupt
        // and wfi.
        intr_on();
        intr_off();

        let mut found = false;
        for p in &(*PROCS) {
            let mut g = p.inner.lock();
            if matches!(g.state, ProcState::RUNNABLE) {
                // Switch to chosen process.  It is the process's job
                // to release its lock and then reacquire it
                // before jumping back to us.
                g.state = ProcState::RUNNING;
                c.curr_proc = Some(p.clone());
                unsafe {
                    swtch::swtch(
                        &c.context as *const _ as *mut _,
                        &p.context as *const _ as *mut _,
                    );
                }

                // Process is done running for now.
                // It should have changed its p->state before coming back.
                c.curr_proc = None;
                found = true;
            }
        }
        if !found {
            // nothing to run; stop running on this core until an interrupt.
            unsafe {
                core::arch::asm!("wfi");
            }
        }
    }
}
