#![no_std]
#![no_main]

use kernel::{
    addr,
    config::NCPU,
    console, logger,
    mm::{
        frame, heap,
        memset::{kvminit, kvminithart},
    },
    println,
    riscv::{
        device::w_tp,
        machine::{
            MIE_STIE, MSTATUS_MPP_MASK, MSTATUS_MPP_S, r_mcounteren, r_menvcfg, r_mie, r_mstatus,
            r_time, w_mcounteren, w_medeleg, w_menvcfg, w_mepc, w_mideleg, w_mie, w_mstatus,
        },
        page::{w_pmpaddr0, w_pmpcfg0},
        plic::{plicinit, plicinithart},
        r_mhartid,
        supervisor::{SIE_SEIE, SIE_SSIE, SIE_STIE, r_sie, w_satp, w_sie, w_stimecmp},
    },
    task::{cpu::cpu_id, pcb, scheduler},
    trap::trapinithart,
};

use core::{
    arch::naked_asm,
    sync::atomic::{AtomicBool, AtomicU8, Ordering},
};

core::arch::global_asm!(include_str!("entry.S"));
const LOGO: &'static str = include_str!("logo.txt");

unsafe fn zero_bss() {
    unsafe {
        let start = addr!(sbss);
        let end = addr!(ebss);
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
    // 早期调试：确认进入start函数
    early_debug("start\n");
    
    unsafe {
        zero_bss();
    }
    early_debug("bss zeroed\n");
    
    // 尝试检测当前模式：如果在S-mode，直接跳转到main
    // 方法：尝试读取mhartid，如果成功则在M-mode，否则在S-mode
    early_debug("testing mode...\n");
    
    // 简单方案：总是假设从OpenSBI启动（S-mode）
    // 直接设置S-mode状态并跳转到main
    early_debug("assuming S-mode (OpenSBI)\n");
    
    // disable paging for now.
    w_satp(0);
    early_debug("satp zeroed\n");
    
    // enable supervisor interrupts
    w_sie(r_sie() | SIE_SEIE | SIE_STIE | SIE_SSIE);
    early_debug("interrupts enabled\n");
    
    // 设置tp寄存器为hartid
    // hartid从entry.S通过a0传递，现在在某个寄存器中
    // 简化：先设置为0，稍后修复
    early_debug("setting tp...\n");
    w_tp(0);
    early_debug("tp set\n");
    
    early_debug("jumping to main...\n");
    // 直接调用main（已在S-mode）
    main();
    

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
static CPU_CNT: AtomicU8 = AtomicU8::new(0);

#[unsafe(no_mangle)]
fn main() -> ! {
    let cpu = option_env!("core").unwrap_or("1").parse().unwrap();
    if cpu > 8 {
        panic!("CPU count must be less than or equal to 8");
    }
    match cpu_id() {
        0 => boot_cpu_main(),
        id => app_cpu_main(id),
    }
    while CPU_CNT.load(Ordering::Relaxed) < cpu {
        spin();
    }
    scheduler()
}

fn boot_cpu_main() {
    // 早期的 UART 调试输出，不依赖任何锁或中断
    early_debug("Boot CPU starting\n");
    
    logger::init();
    console::init();
    early_debug("Console initialized\n");
    
    println!("Hello, xvrsix!");
    heap::init(); // global heap allocator
    early_debug("Heap initialized\n");
    
    frame::init(); // physical page allocator
    early_debug("Frame allocator initialized\n");
    
    kvminit(); // create kernel page table
    early_debug("Kernel page table created\n");
    
    kvminithart(); // turn on paging
    early_debug("Paging enabled\n");
    
    pcb::init(); // process table
    early_debug("Process table initialized\n");
    
    // trapinit(); // trap vectors
    trapinithart(); // install kernel trap vector
    early_debug("Trap handlers installed\n");
    
    plicinit(); // set up interrupt controller
    plicinithart(); // ask PLIC for device interrupts
    early_debug("Interrupts configured\n");
    
    // binit(); // buffer cache
    // iinit(); // inode cache
    // fileinit(); // file table
    // virtio_disk_init(); // emulated hard disk
    // userinit(); // first user process
    println!("{}", LOGO);
    STARTED.store(true, Ordering::SeqCst);
    CPU_CNT.fetch_add(1, Ordering::Relaxed);
    early_debug("Boot CPU initialization complete\n");
    
    // 测试：直接调用关机，不进入调度器
    early_debug("Testing shutdown...\n");
    kernel::syscall::shutdown();
}

/// 早期调试输出，直接写入 UART 寄存器，不依赖任何锁或中断
fn early_debug(s: &str) {
    const UART0: usize = 0x10000000;
    const THR: usize = 0; // 传输保持寄存器
    const LSR: usize = 5; // 线路状态寄存器
    const LSR_TX_IDLE: u8 = 1 << 5; // 传输保持寄存器空闲
    
    // 简化版本：直接写入，不检查状态
    for byte in s.bytes() {
        unsafe {
            // 简单延迟
            for _ in 0..100 {
                core::hint::spin_loop();
            }
            // 直接写入字符
            core::ptr::write_volatile((UART0 + THR) as *mut u8, byte);
            // 额外延迟
            for _ in 0..100 {
                core::hint::spin_loop();
            }
        }
    }
}

fn app_cpu_main(id: usize) {
    while !STARTED.load(Ordering::SeqCst) {
        spin();
    }
    kvminithart(); // turn on paging
    trapinithart(); // install kernel trap vector
    plicinithart(); // ask PLIC for device interrupts
    println!("Hello, hart{}!", id);
    CPU_CNT.fetch_add(1, Ordering::Relaxed);
}

#[allow(dead_code)]
pub fn shutdown(_exit_code: u32) -> ! {
    // 使用 syscall 模块中的关机函数
    kernel::syscall::shutdown();
}

#[inline(always)]
fn spin() {
    core::hint::spin_loop();
}
