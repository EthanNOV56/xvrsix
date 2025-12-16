use alloc::sync::Arc;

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

// pub type PteT = usize;
// pub type PagetableT = Arc<PteT>; // 512 PTEs

// Physical Memory Protection
reg_access!(csr, w, pmpaddr0);
reg_access!(csr, w, pmpcfg0);

// // flush the TLB.
// #[inline(always)]
// pub fn sfence_vma() {
//     unsafe {
//         core::arch::asm!("sfence.vma zero, zero");
//     }
// }
