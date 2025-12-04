use crate::riscv::supervisor::{SSTATUS_SIE, r_sstatus, w_sstatus};

// enable device interrupts
#[inline]
pub fn intr_on() {
    w_sstatus(r_sstatus() | SSTATUS_SIE);
}

// disable device interrupts
#[inline]
pub fn intr_off() {
    w_sstatus(r_sstatus() & !SSTATUS_SIE);
}

// are device interrupts enabled?
#[inline]
pub fn intr_get() -> bool {
    (r_sstatus() & SSTATUS_SIE) != 0
}

reg_access!(reg, r, sp);

// read and write tp, the thread pointer, which holds
// this core's hartid (core number), the index into cpus[].
reg_access!(reg, rw, tp);

reg_access!(reg, r, ra);

// flush the TLB.
#[inline]
pub fn sfence_vma() {
    unsafe {
        // the zero, zero means flush all TLB entries.
        core::arch::asm!("sfence.vma zero, zero");
    }
}
