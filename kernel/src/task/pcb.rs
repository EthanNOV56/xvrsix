use crate::{
    config::{NOFILE, NPROC},
    console::uart::println,
    fs::file::{File, Inode},
    mm::{frame::frame_alloc, memlo::KSTACK, memset::MemorySet, page_table::PageTable},
    sync::{
        channel::Channel,
        spinmutex::{SpinMutex, SpinMutexGuard, pop_off, push_off},
    },
    task::{
        context::Context,
        cpu::curr_cpu,
        id::{Pid, RecycledAllocator},
        swtch::swtch,
        tcb::Tcb,
        trap::TrapFrame,
    },
};

use alloc::{
    sync::{Arc, Weak},
    vec::Vec,
};
use core::array;

use anyhow::Result;
use lazy_static::lazy_static;

lazy_static! {
    pub static ref PROCS: [Arc<Process>; NPROC] = proc_init();
    static ref NEXT_PID: SpinMutex<usize> = SpinMutex::new(1);
    static ref WAIT_LK: SpinMutex<()> = SpinMutex::new(());
    pub static ref USER_INIT: Arc<Process> = userinit();
}

fn proc_init() -> [Arc<Process>; NPROC] {
    let _ = *NEXT_PID;
    let _ = *WAIT_LK;
    array::from_fn(|i| Arc::new(Process::new(i)))
}

pub fn init() {
    let _ = &PROCS;
}

// Set up first user process.
fn userinit() -> Arc<Process> {
    let mut p = allocproc().unwrap();
    p.cwd = namei("/");
    let g = p.inner.lock();
    g.state = ProcState::RUNNABLE;
    p
}

pub enum ProcState {
    UNUSED,
    USED,
    SLEEPING,
    RUNNABLE,
    RUNNING,
    ZOMBIE,
}

pub struct Pcb {
    pub pid: Pid,
    inner: SpinMutex<PCBInner>,
}

/// Inner of Process Control Block
struct PCBInner {
    pub state: ProcState,
    /// is zombie?
    pub is_zombie: bool,
    /// memory set(address space)
    pub memory_set: MemorySet,
    /// parent process
    pub parent: Option<Weak<Pcb>>,
    /// children process
    pub children: Vec<Arc<Pcb>>,
    /// exit code
    pub exit_code: i32,
    /// file descriptor table
    pub fd_table: Vec<FileDes>,
    /// signal flags
    pub signals: SignalFlags,
    /// tasks(also known as threads)
    pub tasks: Vec<Option<Arc<Tcb>>>,
    /// task resource allocator
    pub task_res_allocator: RecycledAllocator,
    /// mutex list
    pub mutex_list: Vec<Option<Arc<dyn Mutex>>>,
    /// semaphore list
    pub semaphore_list: Vec<Option<Arc<Semaphore>>>,
    /// condvar list
    pub condvar_list: Vec<Option<Arc<Condvar>>>,
}

pub struct Process {
    pub inner: SpinMutex<ProcInner>,
    // these are private to the process, so p->lock need not be held.
    pub kstack: usize,                      // Virtual address of kernel stack
    pub sz: usize,                          // Size of process memory (bytes)
    pub pagetable: Option<PageTable>,       // User page table
    pub trapframe: Option<Arc<TrapFrame>>,  // data page for trampoline.S
    pub context: Context,                   // swtch() here to run process
    pub ofile: Option<[Arc<File>; NOFILE]>, //[*mut File; NOFILE], // Open files
    pub cwd: Option<Arc<Inode>>,            // Current directory
}

impl Process {
    pub fn new(i: usize) -> Self {
        Self {
            inner: SpinMutex::new(ProcInner::new()),
            kstack: KSTACK(i - &(*PROCS) as *const _ as usize),
            sz: 0,
            pagetable: None,
            trapframe: None,
            context: Context::new(),
            ofile: None,
            cwd: None,
        }
    }
}

// TODO: fix those ugly *mut
pub struct ProcInner {
    pub state: ProcState,             // Process state
    pub parent: Option<Arc<Process>>, // Parent process
    pub chan: Channel,                // If Some, sleeping on chan
    pub killed: bool,                 // If true, have been killed
    pub xstate: i32,                  // Exit status to be returned to parent's wait
    pub pid: usize,                   // Process ID
}

impl ProcInner {
    pub fn new() -> Self {
        Self {
            state: ProcState::UNUSED,
            parent: None,
            chan: Channel::default(),
            killed: false,
            xstate: 0,
            pid: 0,
        }
    }
}

// Return the current proc, or None.
pub fn curr_proc() -> Option<Arc<Process>> {
    push_off();
    let c = curr_cpu().lock();
    let p = c.curr_proc.clone();
    pop_off();
    p
}

// Sleep on channel chan, releasing condition lock lk.
// Re-acquires lk when awakened.
pub fn sleep<'a, T>(chan: usize, g: &mut SpinMutexGuard<'a, T>, lk: &'a SpinMutex<T>) {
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
    p_lock.chan.set(chan);
    p_lock.state = ProcState::SLEEPING;

    sched();

    // Tidy up.
    p_lock.chan.set_none();

    // Reacquire original lock.
    let _ = p_lock;
    *g = lk.lock();
}

// Switch to scheduler.  Must hold only p->lock
// and have changed proc->state. Saves and restores
// intena because intena is a property of this
// kernel thread, not this CPU. It should
// be proc->intena and proc->noff, but that would
// break in the few places where a lock is held but
// there's no process.
fn sched() {
    let p = curr_proc().unwrap();
    // if(!holding(&p->lock))
    //   panic("sched p->lock");
    // if(mycpu()->noff != 1)
    //   panic("sched locks");
    // if(p->state == RUNNING)
    //   panic("sched running");
    // if(intr_get())
    //   panic("sched interruptible");

    let mut c = unsafe { curr_cpu().exclusive() };
    let intena = c.intr_ena;
    unsafe {
        swtch(&p.context as *const _ as *mut _, &mut c.context as *mut _);
    }
    unsafe {
        curr_cpu().exclusive().intr_ena = intena;
    }
}

// Wake up all processes sleeping on channel chan.
// Caller should hold the condition lock.
pub fn wake_all(chans: usize) {
    let procs = &(*PROCS);
    procs.iter().for_each(|p| {
        let mut guard = p.inner.lock();
        if matches!(guard.state, ProcState::SLEEPING) && guard.chan.is(chans) {
            guard.state = ProcState::RUNNABLE;
        }
    });
}

// Copy from either a user address, or kernel address,
// depending on usr_src.
pub fn either_copyin(dst: *mut u8, user_src: bool, src: usize, len: usize) -> Result<()> {
    // let p = curr_proc().unwrap();
    // if user_src {
    //     copyin(p.pagetable, dst, src, len)
    // } else {
    //     unsafe { memmove(dst, src as *const _, len) };
    //     Ok(())
    // }
    Ok(())
}

// Print a process listing to console.  For debugging.
// Runs when user types ^P on console.
// No lock to avoid wedging a stuck machine further.
pub fn procdump() {
    println("");
    (*PROCS).iter().for_each(|p| {
        let i = p.inner.lock();
        if !matches!(i.state, ProcState::UNUSED) {
            // println!("{} {} {}", i.pid, i.state, i.name);
        }
    });
}

// Look in the process table for an UNUSED proc.
// If found, initialize state required to run in the kernel,
// and return with p->lock held.
// If there are no free procs, or a memory allocation fails, return 0.
fn allocproc() -> Option<Arc<Process>> {
    for p in PROCS.iter() {
        let g = p.inner.lock();
        if matches!(g.state, ProcState::UNUSED) {
            g.pid = allocpid();
            g.state = ProcState::USED;

            // Allocate a trapframe page.
            if let Some(frame) = frame_alloc() {
                p.trapframe = Some(Arc::new(frame));
            } else {
                freeproc(p);
                return None;
            }

            // An empty user page table.
            //   p->pagetable = proc_pagetable(p);
            //   if(p->pagetable == 0){
            //     freeproc(p);
            //     release(&p->lock);
            //     return 0;
            //   }

            // Set up new context to start executing at forkret,
            // which returns to user space.
            //   memset(&p->context, 0, sizeof(p->context));
            //   p->context.ra = (uint64)forkret;
            //   p->context.sp = p->kstack + PGSIZE;
            return Some(p.clone());
        }
    }
    None
}
