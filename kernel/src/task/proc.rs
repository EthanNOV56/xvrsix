use lazy_static::lazy_static;

use crate::{
    config::{NOFILE, NPROC},
    fs::file::{File, Inode},
    riscv::page::PagetableT,
    sync::spinmutex::{SpinMutex, SpinMutexGuard, pop_off, push_off},
    task::{context::Context, cpu::curr_cpu, trap::TrapFrame},
};

lazy_static! {
    static ref PROCS: [Option<Process>; NPROC] = [None; NPROC];
}

pub enum ProcState {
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
pub struct ProcInner {
    pub state: ProcState,     // Process state
    pub parent: *mut Process, // Parent process
    pub chan: *mut (),        // If non-zero, sleeping on chan
    pub killed: bool,         // If non-zero, have been killed
    pub xstate: i32,          // Exit status to be returned to parent's wait
    pub pid: i32,             // Process ID
}

// Return the current proc, or zero if none.
pub fn curr_proc() -> Option<&'static Process> {
    push_off();
    let c = curr_cpu();
    let p = c.curr_proc.as_ref();
    pop_off();
    p
}

// Sleep on channel chan, releasing condition lock lk.
// Re-acquires lk when awakened.
pub fn sleep<'a, T>(chan: *mut (), g: &mut SpinMutexGuard<'a, T>, lk: &'a SpinMutex<T>) {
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

    // sched();

    // Tidy up.
    p_lock.chan = core::ptr::null_mut();

    // Reacquire original lock.
    let _ = p_lock;
    *g = lk.lock();
}

// Wake up all processes sleeping on channel chan.
// Caller should hold the condition lock.
pub unsafe fn wake_all(chans: *mut ()) {
    unsafe {
        let procs = get_procs();
        procs.as_mut_unchecked().iter_mut().for_each(|p| {
            if let Some(p) = p {
                let mut guard = p.inner.lock();
                if matches!(guard.state, ProcState::SLEEPING) && guard.chan == chans {
                    guard.state = ProcState::RUNNABLE;
                }
            }
        });
    }
}
