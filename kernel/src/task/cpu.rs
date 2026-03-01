use alloc::sync::Arc;
use lazy_static::lazy_static;

use crate::{
    config::NCPU,
    dbg::debugln,
    riscv::device::r_tp,
    sync::spinmutex::SpinMutex,
    task::{context::Context, pcb::Process, tcb::Tcb},
};

use core::{
    array,
    sync::atomic::{AtomicBool, AtomicU32},
};

lazy_static! {
    pub static ref CPUS: [SpinMutex<Cpu>; NCPU] = cpus_init();
}

fn cpus_init() -> [SpinMutex<Cpu>; NCPU] {
    array::from_fn(|_| SpinMutex::new(Cpu::new()))
}

// Per-CPU state.
pub struct Cpu {
    pub task: Option<Arc<Tcb>>,      // The task running on this cpu, or null.
    pub curr_proc: Option<Arc<Process>>, // Current process running on this CPU
    pub context: Context,            // swtch() here to enter scheduler().
    pub intr_depth: u32,             // Depth of push_off() nesting.
    pub intr_ena: bool,              // Were interrupts enabled before push_off()?
}

impl Cpu {
    pub fn new() -> Self {
        // debugln("cpu new");
        Self {
            task: None,
            curr_proc: None,
            context: Context::new(),
            intr_depth: 0,
            intr_ena: true,
        }
    }
}

#[inline(always)]
pub fn cpu_id() -> usize {
    r_tp()
}

pub fn curr_cpu() -> &'static SpinMutex<Cpu> {
    let cpus = &(*CPUS);
    &cpus[cpu_id()]
}
