use alloc::sync::Arc;
use lazy_static::lazy_static;

use crate::{
    config::NCPU,
    dbg::debugln,
    riscv::device::r_tp,
    sync::spinmutex::SpinMutex,
    task::{context::Context, proc::Process},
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
    pub curr_proc: Option<Arc<Process>>, // The process running on this cpu, or null.
    pub context: Context,                // swtch() here to enter scheduler().
    pub intr_depth: AtomicU32,           // Depth of push_off() nesting.
    pub intr_ena: AtomicBool,            // Were interrupts enabled before push_off()?
}

impl Cpu {
    pub fn new() -> Self {
        // debugln("cpu new");
        Self {
            curr_proc: None,
            context: Context::new(),
            intr_depth: AtomicU32::new(0),
            intr_ena: AtomicBool::new(true),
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
