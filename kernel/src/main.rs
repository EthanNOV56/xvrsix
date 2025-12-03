#![no_std]
#![no_main]

use crate::proc::cpuid;

use core::sync::atomic::{AtomicBool, Ordering};

static STARTED: AtomicBool = AtomicBool::new(false);

#[no_mangle]
pub extern "C" fn main() -> ! {
    match cpuid() {
        0 => boot_cpu_main(),
        cpuid => application_cpu_main(cpuid),
    }

    scheduler()
}

fn boot_cpu_main() {
    consoleinit();
    printfinit();
    println!();
    println!("xvrsix kernel is booting");
    println!();

    kinit(); // physical page allocator
    kvminit(); // create kernel page table
    kvminithart(); // turn on paging
    procinit(); // process table
    trapinit(); // trap vectors
    trapinithart(); // install kernel trap vector
    plicinit(); // set up interrupt controller
    plicinithart(); // ask PLIC for device interrupts
    binit(); // buffer cache
    iinit(); // inode cache
    fileinit(); // file table
    virtio_disk_init(); // emulated hard disk
    userinit(); // first user process

    STARTED.store(true, Ordering::Release);
}

fn application_cpu_main(cpuid: usize) {
    while !STARTED.load(Ordering::Acquire) {
        core::hint::spin_loop();
    }

    println!("hart {} starting", cpuid);

    kvminithart();
    trapinithart();
    plicinithart();
}
