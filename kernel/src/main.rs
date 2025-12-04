#![no_std]
#![no_main]

mod start;

// core::arch::global_asm!(include_str!("entry.asm"));

fn zero_bss() {
    // Defined in kernel.ld
    unsafe extern "C" {
        static mut sbss: u8;
        static mut ebss: u8;
    }
    unsafe {
        core::ptr::write_bytes(
            &raw mut sbss,
            0,
            (&raw mut ebss as *mut u8).offset_from(&raw mut sbss) as usize,
        );
    }
}

static mut STARTED: AtomicBool = AtomicBool::new(false);

#[unsafe(no_mangle)]
unsafe extern "C" fn rust_main() -> ! {
    zero_bss();
    match cpu_id() {
        0 => {
            println!("[kernel] Hello, xvrsix!");
            unsafe {
                STARTED.store(true, Ordering::SeqCst);
            }
        }
        _ => {
            while !unsafe { STARTED.load(Ordering::SeqCst) } {
                core::hint::spin_loop();
            }
            println!("[kernel] Hello, xvrsix!");
        }
    }
}

// main()
// {
//   if(cpuid() == 0){
//     consoleinit();
//     printfinit();
//     printf("\n");
//     printf("xv6 kernel is booting\n");
//     printf("\n");
//     kinit();         // physical page allocator
//     kvminit();       // create kernel page table
//     kvminithart();   // turn on paging
//     procinit();      // process table
//     trapinit();      // trap vectors
//     trapinithart();  // install kernel trap vector
//     plicinit();      // set up interrupt controller
//     plicinithart();  // ask PLIC for device interrupts
//     binit();         // buffer cache
//     iinit();         // inode cache
//     fileinit();      // file table
//     virtio_disk_init(); // emulated hard disk
//     userinit();      // first user process
//     __sync_synchronize();
//     started = 1;
//   } else {
//     while(started == 0)
//       ;
//     __sync_synchronize();
//     printf("hart %d starting\n", cpuid());
//     kvminithart();    // turn on paging
//     trapinithart();   // install kernel trap vector
//     plicinithart();   // ask PLIC for device interrupts
//   }

//   scheduler();
// }
