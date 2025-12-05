use crate::{
    config::NCPU,
    riscv::device::r_tp,
    task::{context::Context, proc::Process},
};

use core::sync::atomic::{AtomicBool, AtomicU32};

lazy_static! {
    pub static ref CPUS: [Cpu; NCPU] = [Cpu::new(); NCPU];
}

// Per-CPU state.
pub struct Cpu {
    pub curr_proc: Option<Process>, // The process running on this cpu, or null.
    pub context: Context,           // swtch() here to enter scheduler().
    pub intr_depth: AtomicU32,      // Depth of push_off() nesting.
    pub intr_ena: AtomicBool,       // Were interrupts enabled before push_off()?
}

impl Cpu {
    pub const fn new() -> Self {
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

pub fn curr_cpu() -> &'static mut Cpu {
    unsafe { &mut CPUS[cpu_id()] }
}
