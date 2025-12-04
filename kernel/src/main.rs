#![no_std]
#![no_main]

use kernel::{
    config::NCPU,
    memlo::{CLINT_MTIME, CLINT_MTIMECMP},
    riscv::{
        device::w_tp,
        machine::{
            MIE_MTIE, MSTATUS_MIE, MSTATUS_MPP_MASK, MSTATUS_MPP_S, r_mie, r_mstatus, w_medeleg,
            w_mepc, w_mideleg, w_mie, w_mscratch, w_mstatus, w_mtvec,
        },
        r_mhartid,
        supervisor::{SIE_SEIE, SIE_SSIE, SIE_STIE, r_sie, w_satp, w_sie},
    },
};

use core::{
    arch::naked_asm,
    sync::atomic::{AtomicBool, AtomicU8, Ordering},
};

core::arch::global_asm!(include_str!("entry.S"));

// #[used]
// #[link_section = ".bss.start_marker"]
// static SBSS: u8 = 0;

// #[used]
// #[link_section = ".bss.end_marker"]
// static EBSS: u8 = 0;

unsafe fn zero_bss() {
    extern "C" {
        static __sbss: u8;
        static __ebss: u8;
    }
    unsafe {
        let start = &__sbss as *const _ as usize;
        let end = &__ebss as *const _ as usize;
        core::ptr::write_bytes(start as *mut u8, 0, end - start);
    }
}

// entry.S needs one stack per CPU.
#[allow(non_upper_case_globals)]
static mut stack0: [u8; 4096 * NCPU] = [0; 4096 * NCPU];

// scratch area for timer interrupt, one per CPU.
static mut TIMER_SCRATCH: [[usize; 5]; NCPU] = [[0; 5]; NCPU];

#[unsafe(naked)]
#[unsafe(no_mangle)]
unsafe extern "C" fn timervec() -> ! {
    naked_asm!(
         // start.rs has set up the memory that mscratch points to:
         // scratch[0,8,16] : register save area.
         // scratch[32] : address of CLINT's MTIMECMP register.
         // scratch[40] : desired interval between interrupts.

        "csrrw a0, mscratch, a0",
        "sd a1, 0(a0)",
        "sd a2, 8(a0)",
        "sd a3, 16(a0)"

        // schedule the next timer interrupt
         // by adding interval to mtimecmp.
        "ld a1, 32(a0)", // CLINT_MTIMECMP(hart)
        "ld a2, 40(a0)", // interval
        "ld a3, 0(a1)",
        "add a3, a3, a2",
        "sd a3, 0(a1)",

         // raise a supervisor software interrupt.
        "li a1, 2",
        "csrw sip, a1",

        "ld a3, 16(a0)",
        "ld a2, 8(a0)",
        "ld a1, 0(a0)",
        "csrrw a0, mscratch, a0",

        "mret",
    )
}

// entry.S jumps here in machine mode on stack0.
#[unsafe(no_mangle)]
pub fn start() -> ! {
    unsafe {
        zero_bss();
    }
    // set M Previous Privilege mode to Supervisor, for mret.
    let mut x = r_mstatus();
    x &= !MSTATUS_MPP_MASK;
    x |= MSTATUS_MPP_S;
    w_mstatus(x);

    // set M Exception Program Counter to main, for mret.
    // requires gcc -mcmodel=medany
    w_mepc(main as usize);

    // disable paging for now.
    w_satp(0);

    // delegate all interrupts and exceptions to supervisor mode.
    w_medeleg(0xFFFF);
    w_mideleg(0xFFFF);
    w_sie(r_sie() | SIE_SEIE | SIE_STIE | SIE_SSIE);

    // ask for clock interrupts.
    timer_init();

    // keep each CPU's hartid in its tp register, for cpuid().
    let id = r_mhartid();
    w_tp(id);

    // switch to supervisor mode and jump to main().
    unsafe {
        core::arch::asm!("mret", options(noreturn));
    }
}

// set up to receive timer interrupts in machine mode,
// which arrive at timervec in kernelvec.S,
// which turns them into software interrupts for
// devintr() in trap.rs.
fn timer_init() {
    // each CPU has a separate source of timer interrupts.
    let id = r_mhartid();

    // ask the CLINT for a timer interrupt.
    const INTERVAL: usize = 1000000; // cycles; about 1/10th second in qemu.
    unsafe {
        let curr_time = core::ptr::read_volatile(CLINT_MTIME as *const usize);
        core::ptr::write_volatile(CLINT_MTIMECMP(id) as *mut usize, curr_time + INTERVAL);
    }

    // prepare information in scratch[] for timervec.
    unsafe {
        let scratch = &mut TIMER_SCRATCH[id];
        scratch[3] = CLINT_MTIMECMP(id) as _;
        scratch[4] = INTERVAL as _;
        w_mscratch(scratch as *const _ as _);
    }

    // set the machine-mode trap handler.
    w_mtvec(timervec as _);
    // enable machine-mode interrupts.
    w_mstatus(r_mstatus() | MSTATUS_MIE);

    // enable machine-mode timer interrupts.
    w_mie(r_mie() | MIE_MTIE);
}

static STARTED: AtomicBool = AtomicBool::new(false);

pub fn main() -> ! {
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
