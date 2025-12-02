use crate::{NCPU, SpinLock, page::PagetableT};
use core::sync::atomic::AtomicI32;

#[repr(C)]
pub struct Context {
    pub ra: u64,
    pub sp: u64,

    // callee-saved
    pub s0: u64,
    pub s1: u64,
    pub s2: u64,
    pub s3: u64,
    pub s4: u64,
    pub s5: u64,
    pub s6: u64,
    pub s7: u64,
    pub s8: u64,
    pub s9: u64,
    pub s10: u64,
    pub s11: u64,
}

// Per-CPU state.
pub struct Cpu {
    pub curr_proc: Option<Process>, // The process running on this cpu, or null.
    pub context: Context,           // swtch() here to enter scheduler().
    pub noff: AtomicI32,            // Depth of push_off() nesting.
    pub intena: bool,               // Were interrupts enabled before push_off()?
}

pub static mut CPUS: [Cpu; NCPU] = {
    const INIT_CPU: Cpu = Cpu {
        curr_proc: None,
        context: Context::new(),
        intena: false,
        noff: AtomicI32::new(0),
    };
    [INIT_CPU; NCPU] // 重复NCPU次
};

// per-process data for the trap handling code in trampoline.S.
// sits in a page by itself just under the trampoline page in the
// user page table. not specially mapped in the kernel page table.
// the sscratch register points here.
// uservec in trampoline.S saves user registers in the trapframe,
// then initializes registers from the trapframe's
// kernel_sp, kernel_hartid, kernel_satp, and jumps to kernel_trap.
// usertrapret() and userret in trampoline.S set up
// the trapframe's kernel_*, restore user registers from the
// trapframe, switch to the user page table, and enter user space.
// the trapframe includes callee-saved user registers like s0-s11 because the
// return-to-user path via usertrapret() doesn't return through
// the entire kernel call stack.
#[repr(C)]
struct TrapFrame {
    /*   0 */ kernel_satp: u64, // kernel page table
    /*   8 */ kernel_sp: u64, // top of process's kernel stack
    /*  16 */ kernel_trap: u64, // usertrap()
    /*  24 */ epc: u64, // saved user program counter
    /*  32 */ kernel_hartid: u64, // saved kernel tp
    /*  40 */ ra: u64,
    /*  48 */ sp: u64,
    /*  56 */ gp: u64,
    /*  64 */ tp: u64,
    /*  72 */ t0: u64,
    /*  80 */ t1: u64,
    /*  88 */ t2: u64,
    /*  96 */ s0: u64,
    /* 104 */ s1: u64,
    /* 112 */ a0: u64,
    /* 120 */ a1: u64,
    /* 128 */ a2: u64,
    /* 136 */ a3: u64,
    /* 144 */ a4: u64,
    /* 152 */ a5: u64,
    /* 160 */ a6: u64,
    /* 168 */ a7: u64,
    /* 176 */ s2: u64,
    /* 184 */ s3: u64,
    /* 192 */ s4: u64,
    /* 200 */ s5: u64,
    /* 208 */ s6: u64,
    /* 216 */ s7: u64,
    /* 224 */ s8: u64,
    /* 232 */ s9: u64,
    /* 240 */ s10: u64,
    /* 248 */ s11: u64,
    /* 256 */ t3: u64,
    /* 264 */ t4: u64,
    /* 272 */ t5: u64,
    /* 280 */ t6: u64,
}

enum ProcState {
    UNUSED,
    SLEEPING,
    RUNNABLE,
    RUNNING,
    ZOMBIE,
}

struct Process {
    inner: SpinLock<ProcInner>,
}

struct ProcInner {
    state: ProcState,     // Process state
    parent: *mut Process, // Parent process
    chan: *mut (),        // If non-zero, sleeping on chan
    killed: bool,         // If non-zero, have been killed
    xstate: i32,          // Exit status to be returned to parent's wait
    pid: i32,             // Process ID

    // these are private to the process, so p->lock need not be held.(what?)
    kstack: u64,                   // Virtual address of kernel stack
    sz: u64,                       // Size of process memory (bytes)
    pagetable: PagetableT,         // User page table
    trapframe: *mut TrapFrame,     // data page for trampoline.S
    context: Context,              // swtch() here to run process
    ofile: [Option<File>; NOFILE], // Open files
    cwd: Option<Inode>,            // Current directory
    name: [u8; 16],                // Process name (debugging)
}
