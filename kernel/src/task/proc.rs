use crate::{
    config::{NOFILE, NPROC},
    fs::file::{File, Inode},
    mm::{memlo::KSTACK, string::memmove, vm::copyin},
    riscv::page::PagetableT,
    sync::spinmutex::{SpinMutex, SpinMutexGuard, pop_off, push_off},
    task::{context::Context, cpu::curr_cpu, trap::TrapFrame},
};

use anyhow::Result;
use lazy_static::lazy_static;

lazy_static! {
    pub static ref PROCS: [Process; NPROC] = init();
    static ref NEXT_PID: SpinMutex<usize> = SpinMutex::new(1);
    static ref WAIT_LK: SpinMutex<()> = SpinMutex::new(());
}

fn init() -> [Process; NPROC] {
    let _ = *NEXT_PID;
    let _ = *WAIT_LK;
    (0..NPROC).map(|i| Process::new(i)).collect()
}

pub enum ProcState {
    UNUSED,
    SLEEPING,
    RUNNABLE,
    RUNNING,
    ZOMBIE,
}

#[repr(C)]
pub struct Process {
    pub inner: SpinMutex<ProcInner>,
    // these are private to the process, so p->lock need not be held.
    pub kstack: usize,              // Virtual address of kernel stack
    pub sz: usize,                  // Size of process memory (bytes)
    pub pagetable: PagetableT,      // User page table
    pub trapframe: *mut TrapFrame,  // data page for trampoline.S
    pub context: Context,           // swtch() here to run process
    pub ofile: [*mut File; NOFILE], // Open files
    pub cwd: *mut Inode,            // Current directory
}

impl Process {
    pub const fn new(i: usize) -> Self {
        Self {
            inner: SpinMutex::new(ProcInner::new()),
            kstack: KSTACK(i - &*PROCS as *const _ as usize),
            sz: 0,
            pagetable: PagetableT::new(),
            trapframe: ptr::null_mut(),
            context: Context::new(),
            ofile: [ptr::null_mut(); NOFILE],
            cwd: ptr::null_mut(),
        }
    }
}

// TODO: fix those ugly *mut
#[repr(C)]
pub struct ProcInner {
    pub state: ProcState,     // Process state
    pub parent: *mut Process, // Parent process
    pub chan: *mut usize,     // If non-zero, sleeping on chan
    pub killed: bool,         // If non-zero, have been killed
    pub xstate: i32,          // Exit status to be returned to parent's wait
    pub pid: usize,           // Process ID
}

impl ProcInner {
    pub const fn new() -> Self {
        Self {
            state: ProcState::UNUSED,
            parent: ptr::null_mut(),
            chan: ptr::null_mut(),
            killed: false,
            xstate: 0,
            pid: 0,
        }
    }
}

// Return the current proc, or None.
pub fn curr_proc() -> Option<&'static Process> {
    push_off();
    let c = curr_cpu();
    let p = c.curr_proc.as_ref();
    pop_off();
    p
}

// Sleep on channel chan, releasing condition lock lk.
// Re-acquires lk when awakened.
pub fn sleep<'a, T>(chan: *mut usize, g: &mut SpinMutexGuard<'a, T>, lk: &'a SpinMutex<T>) {
    let p = curr_proc().unwrap();

    // Must acquire p->lock in order to
    // change p->state and then call sched.
    // Once we hold p->lock, we can be
    // guaranteed that we won't miss any wakeup
    // (wakeup locks p->lock),
    // so it's okay to release lk.

    let mut p_lock = p.inner.lock(); //DOC: sleeplock1
    let _ = g;
    // Go to sleep.
    p_lock.chan = chan;
    p_lock.state = ProcState::SLEEPING;

    sched();

    // Tidy up.
    p_lock.chan = core::ptr::null_mut();

    // Reacquire original lock.
    let _ = p_lock;
    *g = lk.lock();
}

// Wake up all processes sleeping on channel chan.
// Caller should hold the condition lock.
pub fn wake_all(chans: *mut usize) {
    let procs = *PROCS;
    procs.as_mut_unchecked().iter_mut().for_each(|p| {
        if let Some(p) = p {
            let mut guard = p.inner.lock();
            if matches!(guard.state, ProcState::SLEEPING) && guard.chan == chans {
                guard.state = ProcState::RUNNABLE;
            }
        }
    });
}

// Copy from either a user address, or kernel address,
// depending on usr_src.
pub fn either_copyin(dst: *mut u8, user_src: bool, src: usize, len: usize) -> Result<()> {
    let p = curr_proc().unwrap();
    if user_src {
        copyin(p.pagetable, dst, src, len)
    } else {
        unsafe { memmove(dst, src as *const _, len) };
        Ok(())
    }
}
