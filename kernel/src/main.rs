#![no_std]
#![no_main]

use kernel::{
    println,
    proc::{cpu_id, scheduler},
};

use core::sync::atomic::{AtomicBool, Ordering};

mod console;
mod start;

static STARTED: AtomicBool = AtomicBool::new(false);

pub fn rust_main() -> ! {
    match cpu_id() {
        0 => boot_cpu_main(),
        id => app_cpu_main(id),
    }
    scheduler()
}

fn boot_cpu_main() {
    console::init();
    println!("[kernel] Hello, xvrsix!");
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
    STARTED.store(true, Ordering::SeqCst);
}

fn app_cpu_main(id: usize) {
    while !STARTED.load(Ordering::SeqCst) {
        core::hint::spin_loop();
    }
    //     kvminithart();    // turn on paging
    //     trapinithart();   // install kernel trap vector
    //     plicinithart();   // ask PLIC for device interrupts
    println!("[kernel] Hello, hart{}!", id);
}
