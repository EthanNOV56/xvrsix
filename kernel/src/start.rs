use kernel::{
    memlo::{CLINT_MTIME, CLINT_MTIMECMP},
    param::NCPU,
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

use crate::rust_main;

core::arch::global_asm!(include_str!("entry.S"));
core::arch::global_asm!(include_str!("kernelvec.S"));

#[repr(C)]
struct TimerScratch {
    pub saved_regs: [u64; 4], // [0..3]: space for timervec to save registers.
    pub mtimecmp_addr: u64,   // [4]: address of CLINT MTIMECMP register.
    pub interval: u64,        // [5]: desired interval (in cycles) between timer interrupts.
    pub reserved: [u64; 26],  // [6..31]
}

impl TimerScratch {
    pub const fn new() -> Self {
        TimerScratch {
            saved_regs: [0; 4],
            mtimecmp_addr: 0,
            interval: 0,
            reserved: [0; 26],
        }
    }
}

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

// entry.S needs one stack per CPU.
#[allow(non_upper_case_globals)]
static mut stack0: [u8; 4096 * NCPU] = [0; 4096 * NCPU];

// scratch area for timer interrupt, one per CPU.
static mut MSCRATCH: [TimerScratch; NCPU] = [const { TimerScratch::new() }; NCPU];

// assembly code in kernelvec.S for machine-mode timer interrupt.
unsafe extern "C" {
    fn timervec();
}

// entry.S jumps here in machine mode on stack0.
#[unsafe(no_mangle)]
pub fn start() -> ! {
    zero_bss();
    // set M Previous Privilege mode to Supervisor, for mret.
    let mut x = r_mstatus();
    x &= !MSTATUS_MPP_MASK;
    x |= MSTATUS_MPP_S;
    w_mstatus(x);

    // set M Exception Program Counter to main, for mret.
    // requires gcc -mcmodel=medany
    w_mepc(rust_main as usize);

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
        let scratch = &mut MSCRATCH[id];
        scratch.mtimecmp_addr = CLINT_MTIMECMP(id) as _;
        scratch.interval = INTERVAL as _;
        w_mscratch(scratch as *const _ as _);
    }

    // set the machine-mode trap handler.
    w_mtvec(timervec as _);
    // enable machine-mode interrupts.
    w_mstatus(r_mstatus() | MSTATUS_MIE);

    // enable machine-mode timer interrupts.
    w_mie(r_mie() | MIE_MTIE);
}
