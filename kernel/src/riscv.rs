#![allow(non_snake_case)]

macro_rules! reg_access {
    (csr, r, $reg:ident) => {
        paste::paste! {
            #[inline]
            pub fn [<r_ $reg>]() -> usize {
                let mut value: usize;
                unsafe {
                    core::arch::asm!(concat!("csrr {}, ", stringify!($reg)), out(reg) value);
                }
                value
            }
        }
    };

    (csr, w, $reg:ident) => {
        paste::paste! {
            #[inline]
            pub fn [<w_ $reg>](value: usize) {
                unsafe {
                    core::arch::asm!(concat!("csrw ", stringify!($reg), ", {}"), in(reg) value);
                }
            }
        }
    };

    (csr, rw, $reg:ident) => {
        reg_access!(csr, r, $reg);
        reg_access!(csr, w, $reg);
    };

    (reg, r, $reg:ident) => {
        paste::paste! {
            #[inline]
            pub fn [<r_ $reg>]() -> usize {
                let mut value: usize;
                unsafe {
                    core::arch::asm!(concat!("mv {}, ", stringify!($reg)), out(reg) value);
                }
                value
            }
        }
    };

    (reg, w, $reg:ident) => {
        paste::paste! {
            #[inline]
            pub fn [<w_ $reg>](value: usize) {
                unsafe {
                    core::arch::asm!(concat!("mv ", stringify!($reg), ", {}"), in(reg) value);
                }
            }
        }
    };

    (reg, rw, $reg:ident) => {
        reg_access!(reg, r, $reg);
        reg_access!(reg, w, $reg);
    };
}

// which hart (core) is this?
#[inline]
fn get_hartid() -> usize {
    let hartid: usize;
    unsafe {
        core::arch::asm!("csrr {}, mhartid", out(reg) hartid);
    }
    hartid
}

pub mod machine {
    // Machine Status Register, mstatus
    pub const MSTATUS_MPP_MASK: usize = 3 << 11; // previous mode.
    pub const MSTATUS_MPP_M: usize = 3 << 11;
    pub const MSTATUS_MPP_S: usize = 1 << 11;
    pub const MSTATUS_MPP_U: usize = 0 << 11;
    pub const MSTATUS_MIE: usize = 1 << 3; // machine-mode interrupt enable.

    reg_access!(csr, rw, mstatus);

    // machine exception program counter, holds the
    // instruction address to which a return from
    // exception will go.
    reg_access!(csr, w, mepc);

    // Machine-mode Interrupt Enable
    pub const MIE_MEIE: usize = 1 << 11; // external
    pub const MIE_MTIE: usize = 1 << 7; // timer
    pub const MIE_MSIE: usize = 1 << 3; // software

    reg_access!(csr, rw, mie);

    // Machine Exception Delegation
    reg_access!(csr, rw, medeleg);

    // Machine Interrupt Delegation
    reg_access!(csr, rw, mideleg);

    reg_access!(csr, w, mscratch);

    // Machine-mode Counter-Enable
    reg_access!(csr, rw, mcounteren);

    // machine-mode cycle counter
    reg_access!(csr, r, mtime);
}

pub mod supervisor {
    // Supervisor Status Register, sstatus
    pub const SSTATUS_SPP: usize = 1 << 8; // Previous mode, 1=Supervisor, 0=User
    pub const SSTATUS_SPIE: usize = 1 << 5; // Supervisor Previous Interrupt Enable
    pub const SSTATUS_UPIE: usize = 1 << 4; // User Previous Interrupt Enable
    pub const SSTATUS_SIE: usize = 1 << 1; // Supervisor Interrupt Enable
    pub const SSTATUS_UIE: usize = 1 << 0; // User Interrupt Enable

    reg_access!(csr, rw, sstatus);

    // Supervisor Interrupt Pending
    reg_access!(csr, rw, sip);

    // Supervisor Interrupt Enable
    pub const SIE_SEIE: usize = 1 << 9; // external
    pub const SIE_STIE: usize = 1 << 5; // timer
    pub const SIE_SSIE: usize = 1 << 1; // software

    reg_access!(csr, rw, sie);

    // supervisor exception program counter, holds the
    // instruction address to which a return from
    // exception will go.
    reg_access!(csr, w, sepc);

    // Supervisor Trap-Vector Base Address
    // low two bits are mode.
    reg_access!(csr, rw, stvec);

    // supervisor address translation and protection;
    // holds the address of the page table.
    reg_access!(csr, rw, satp);

    // Supervisor Scratch register, for early trap handler in trampoline.S.
    reg_access!(csr, w, sscratch);

    // Supervisor Trap Cause
    reg_access!(csr, r, scause);

    // Supervisor Trap Value
    reg_access!(csr, r, stval);
}

pub mod page {
    // use riscv's sv39 page table scheme.
    pub const SATP_SV39: usize = 8 << 60;

    pub const fn MAKE_SATP(pagetable: usize) -> usize {
        SATP_SV39 | (pagetable >> 12)
    }

    pub const PGSIZE: usize = 4096; // bytes per page
    pub const PGSHIFT: usize = 12; // bits of offset within a page

    pub const fn PGROUNDUP(sz: usize) -> usize {
        (sz + PGSIZE - 1) & !(PGSIZE - 1)
    }

    pub const fn PGROUNDDOWN(a: usize) -> usize {
        a & !(PGSIZE - 1)
    }

    pub const PTE_V: usize = 1 << 0; // valid
    pub const PTE_R: usize = 1 << 1;
    pub const PTE_W: usize = 1 << 2;
    pub const PTE_X: usize = 1 << 3;
    pub const PTE_U: usize = 1 << 4; // 1 -> user can access

    // shift a physical address to the right place for a PTE.
    pub const fn PA2PTE(pa: usize) -> usize {
        (((pa as u64) >> 12) << 10) as usize
    }

    pub const fn PTE2PA(pte: usize) -> usize {
        ((pte >> 10) << 12) as usize
    }

    pub const fn PTE_FLAGS(pte: usize) -> usize {
        (pte & 0x3FF) as usize
    }

    // extract the three 9-bit page table indices from a virtual address.
    pub const PXMASK: usize = 0x1FF; // 9 bits
    pub const fn PXSHIFT(level: usize) -> usize {
        PGSHIFT + (9 * level)
    }
    pub const fn PX(level: usize, va: usize) -> usize {
        ((va >> PXSHIFT(level)) & PXMASK) as usize
    }

    // one beyond the highest possible virtual address.
    // MAXVA is actually one bit less than the max allowed by
    // Sv39, to avoid having to sign-extend virtual addresses
    // that have the high bit set.
    pub const MAXVA: usize = 1 << (9 + 9 + 9 + 12 - 1);

    pub type PteT = u64;
    pub type PagetableT = *mut PteT; // 512 PTEs
}

pub mod device {
    use super::supervisor::*;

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
}
