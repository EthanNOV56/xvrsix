use crate::{
    config::NOFILE,
    fs::file::{File, Inode},
    riscv::page::PagetableT,
    sync::spinmutex::SpinMutex,
    task::{context::Context, trap::TrapFrame},
};

enum ProcState {
    UNUSED,
    SLEEPING,
    RUNNABLE,
    RUNNING,
    ZOMBIE,
}

pub struct Process {
    pub inner: SpinMutex<ProcInner>,
    // these are private to the process, so p->lock need not be held.
    kstack: u64,                // Virtual address of kernel stack
    sz: u64,                    // Size of process memory (bytes)
    pagetable: PagetableT,      // User page table
    trapframe: *mut TrapFrame,  // data page for trampoline.S
    context: Context,           // swtch() here to run process
    ofile: [*mut File; NOFILE], // Open files
    cwd: *mut Inode,            // Current directory
}

// TODO: fix those ugly *mut
struct ProcInner {
    pub state: ProcState,     // Process state
    pub parent: *mut Process, // Parent process
    pub chan: *mut (),        // If non-zero, sleeping on chan
    pub killed: bool,         // If non-zero, have been killed
    pub xstate: i32,          // Exit status to be returned to parent's wait
    pub pid: i32,             // Process ID
}
