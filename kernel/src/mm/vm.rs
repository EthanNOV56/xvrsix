use anyhow::Result;

use crate::riscv::page::PagetableT;

// Copy from user to kernel.
// Copy len bytes to dst from virtual address srcva in a given page table.
pub fn copyin(pagetable: PagetableT, dst: &[u8], srcva: usize, len: usize) -> Result<()> {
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
    Ok(())
}
