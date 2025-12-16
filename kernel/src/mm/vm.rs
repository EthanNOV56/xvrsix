use crate::mm::page_table::PageTable;

use anyhow::Result;
use lazy_static::lazy_static;

/*
 * the kernel's page table.
 */
lazy_static! {
    static ref KERNEL_PAGETABLE: PageTable = kvm_make();
}

// Make a direct-map page table for the kernel.
fn kvm_make() -> PageTable {
    let mut kpgtbl = PageTable::new();

    // uart registers
    //   kvmmap(kpgtbl, UART0, UART0, PGSIZE, PTE_R | PTE_W);

    //   // virtio mmio disk interface
    //   kvmmap(kpgtbl, VIRTIO0, VIRTIO0, PGSIZE, PTE_R | PTE_W);

    //   // PLIC
    //   kvmmap(kpgtbl, PLIC, PLIC, 0x4000000, PTE_R | PTE_W);

    //   // map kernel text executable and read-only.
    //   kvmmap(kpgtbl, KERNBASE, KERNBASE, (uint64)etext-KERNBASE, PTE_R | PTE_X);

    //   // map kernel data and the physical RAM we'll make use of.
    //   kvmmap(kpgtbl, (uint64)etext, (uint64)etext, PHYSTOP-(uint64)etext, PTE_R | PTE_W);

    //   // map the trampoline for trap entry/exit to
    //   // the highest virtual address in the kernel.
    //   kvmmap(kpgtbl, TRAMPOLINE, (uint64)trampoline, PGSIZE, PTE_R | PTE_X);

    //   // allocate and map a kernel stack for each process.
    //   proc_mapstacks(kpgtbl);

    kpgtbl
}

// Initialize the kernel_pagetable, shared by all CPUs.
pub fn init() {
    let _ = *KERNEL_PAGETABLE;
}

// Copy from user to kernel.
// Copy len bytes to dst from virtual address srcva in a given page table.
// pub fn copyin(pagetable: PagetableT, dst: &[u8], srcva: usize, len: usize) -> Result<()> {
//   uint64 n, va0, pa0;

//   while(len > 0){
//     va0 = PGROUNDDOWN(srcva);
//     pa0 = walkaddr(pagetable, va0);
//     if(pa0 == 0) {
//       if((pa0 = vmfault(pagetable, va0, 0)) == 0) {
//         return -1;
//       }
//     }
//     n = PGSIZE - (srcva - va0);
//     if(n > len)
//       n = len;
//     memmove(dst, (void *)(pa0 + (srcva - va0)), n);

//     len -= n;
//     dst += n;
//     srcva = va0 + PGSIZE;
//   }
//   return 0;
//     Ok(())
// }
