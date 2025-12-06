#![no_std]
#![no_main]

use kernel::{
    config::NCPU,
    console::{self, uart::uartputc_sync},
    logger::{self, *},
    mm::memlo::{CLINT_MTIME, CLINT_MTIMECMP},
    println,
    riscv::{
        device::w_tp,
        machine::{
            MIE_MTIE, MIE_STIE, MSTATUS_MIE, MSTATUS_MPP_MASK, MSTATUS_MPP_S, r_mcounteren,
            r_menvcfg, r_mie, r_mstatus, r_time, w_mcounteren, w_medeleg, w_menvcfg, w_mepc,
            w_mideleg, w_mie, w_mscratch, w_mstatus, w_mtvec,
        },
        page::{w_pmpaddr0, w_pmpcfg0},
        r_mhartid,
        supervisor::{SIE_SEIE, SIE_SSIE, SIE_STIE, r_sie, w_satp, w_sie, w_stimecmp},
    },
    task::{cpu::cpu_id, scheduler},
};

use core::{
    arch::naked_asm,
    ptr::addr_of,
    sync::atomic::{AtomicBool, Ordering},
};

use crate::uart::print;

core::arch::global_asm!(include_str!("trap.S"));
core::arch::global_asm!(include_str!("entry.S"));
const LOGO: &'static str = include_str!("logo.txt");

unsafe fn zero_bss() {
    unsafe extern "C" {
        static __sbss: usize;
        static __ebss: usize;
    }
    unsafe {
        let start = &__sbss as *const _ as usize;
        let end = &__ebss as *const _ as usize;
        core::ptr::write_bytes(start as *mut u8, 0, end - start);
    }
}

// entry.S needs one stack per CPU.
#[used]
#[unsafe(no_mangle)]
#[allow(non_upper_case_globals)]
static mut stack0: [u8; 4096 * NCPU] = [0; 4096 * NCPU];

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
        "sd a3, 16(a0)",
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
    w_mepc(main as *const () as _);

    // disable paging for now.
    w_satp(0);

    // delegate all interrupts and exceptions to supervisor mode.
    w_medeleg(0xFFFF);
    w_mideleg(0xFFFF);
    w_sie(r_sie() | SIE_SEIE | SIE_STIE | SIE_SSIE);

    // configure Physical Memory Protection to give supervisor mode
    // access to all of physical memory.
    w_pmpaddr0(0x3FFFFFFFFFFFFF);
    w_pmpcfg0(0xF);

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
    // enable supervisor-mode timer interrupts.
    w_mie(r_mie() | MIE_STIE);

    // enable the sstc extension (i.e. stimecmp).
    w_menvcfg(r_menvcfg() | (1 << 63));

    // allow supervisor to use stimecmp and time.
    w_mcounteren(r_mcounteren() | 2);

    // ask for the very first timer interrupt.
    w_stimecmp(r_time() + 1000000);
}

static STARTED: AtomicBool = AtomicBool::new(false);

fn main() -> ! {
    unsafe extern "C" {
        static stext: u8; // begin addr of text segment
        static etext: u8; // end addr of text segment
        static srodata: u8; // start addr of Read-Only data segment
        static erodata: u8; // end addr of Read-Only data ssegment
        static sdata: u8; // start addr of data segment
        static edata: u8; // end addr of data segment
        static __sbss: u8; // start addr of BSS segment
        static __ebss: u8; // end addr of BSS segment
        static boot_stack_lower_bound: u8; // stack lower bound
        static boot_stack_top: u8; // stack top
    }
    print("hello");
    // logger::init();
    // console::init();
    println!("Hello, xvrsix!");
    println!("{}", LOGO);

    trace!(
        "[kernel] .text [{:#x}, {:#x})",
        addr_of!(stext) as usize,
        addr_of!(etext) as usize
    );
    debug!(
        "[kernel] .rodata [{:#x}, {:#x})",
        addr_of!(srodata) as usize,
        addr_of!(erodata) as usize
    );
    info!(
        "[kernel] .data [{:#x}, {:#x})",
        addr_of!(sdata) as usize,
        addr_of!(edata) as usize
    );
    warn!(
        "[kernel] boot_stack top=bottom={:#x}, lower_bound={:#x}",
        addr_of!(boot_stack_top) as usize,
        addr_of!(boot_stack_lower_bound) as usize
    );
    error!(
        "[kernel] .bss [{:#x}, {:#x})",
        addr_of!(__sbss) as usize,
        addr_of!(__ebss) as usize
    );

    shutdown(0)
    // match cpu_id() {
    //     0 => boot_cpu_main(),
    //     id => app_cpu_main(id),
    // }
    // scheduler()
}

fn boot_cpu_main() {
    // console::init();
    // println!("[kernel] Hello, xvrsix!");
    // kinit(); // physical page allocator
    // kvminit(); // create kernel page table
    // kvminithart(); // turn on paging
    // procinit(); // process table
    // trapinit(); // trap vectors
    // trapinithart(); // install kernel trap vector
    // plicinit(); // set up interrupt controller
    // plicinithart(); // ask PLIC for device interrupts
    // binit(); // buffer cache
    // iinit(); // inode cache
    // fileinit(); // file table
    // virtio_disk_init(); // emulated hard disk
    // userinit(); // first user process
    STARTED.store(true, Ordering::SeqCst);
}

fn app_cpu_main(id: usize) {
    while !STARTED.load(Ordering::SeqCst) {
        core::hint::spin_loop();
    }
    // kvminithart(); // turn on paging
    // trapinithart(); // install kernel trap vector
    // plicinithart(); // ask PLIC for device interrupts
    // println!("[kernel] Hello, hart{}!", id);
}

pub fn shutdown(exit_code: u32) -> ! {
    const VIRT_TEST: usize = 0x100000;
    unsafe {
        core::ptr::write_volatile(VIRT_TEST as *mut u32, exit_code | 0x5555);
    }
    loop {}
}

mod uart {
    const UART_BASE: usize = 0x10000000;

    // 检查发送缓冲区是否为空
    fn is_transmit_ready() -> bool {
        let lsr = (UART_BASE + 5) as *const u8;
        unsafe { (lsr.read_volatile() & 0x20) != 0 }
    }

    pub fn putchar(c: u8) {
        unsafe {
            // 等待发送缓冲区就绪
            while !is_transmit_ready() {
                core::hint::spin_loop();
            }

            let ptr = UART_BASE as *mut u8;
            ptr.write_volatile(c);

            // 小延时确保字符发送完成
            for _ in 0..100 {
                core::hint::spin_loop();
            }
        }
    }

    pub fn print(s: &str) {
        for c in s.bytes() {
            putchar(c);
        }
    }

    pub fn println(s: &str) {
        print(s);
        putchar(b'\n');
    }
}
