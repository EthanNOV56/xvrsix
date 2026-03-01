use crate::{
    config::{NOFILE, NPROC},
    console::uart::println,
    fs::file::{File, Inode},
    mm::{frame::{frame_alloc, FrameTracker}, memlo::KSTACK, memset::MemorySet, page_table::PageTable},
    sync::{
        channel::Channel,
        spinmutex::{Mutex, SpinMutex, SpinMutexGuard, pop_off, push_off},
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

// Placeholder types for unimplemented features
pub struct FileDes;
pub struct SignalFlags;
pub struct Semaphore;
pub struct Condvar;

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
    let p = allocproc().unwrap();
    {
        let mut g = p.inner.lock();
        g.cwd = namei("/");
        g.state = ProcState::RUNNABLE;
    }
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

impl Pcb {
    pub fn inner_exclusive_access(&self) -> impl core::ops::DerefMut<Target = PCBInner> + '_ {
        self.inner.lock()
    }
}

/// Inner of Process Control Block
pub struct PCBInner {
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
    // pub fd_table: Vec<FileDes>,
    /// signal flags
    // pub signals: SignalFlags,
    /// tasks(also known as threads)
    pub tasks: Vec<Option<Arc<Tcb>>>,
    /// task resource allocator
    pub task_res_allocator: RecycledAllocator,
    // pub mutex_list: Vec<Option<Arc<dyn Mutex>>>,
    // pub semaphore_list: Vec<Option<Arc<Semaphore>>>,
    // pub condvar_list: Vec<Option<Arc<Condvar>>>,
}

impl PCBInner {
    pub fn alloc_tid(&mut self) -> usize {
        self.task_res_allocator.alloc()
    }
    
    pub fn dealloc_tid(&mut self, tid: usize) {
        self.task_res_allocator.free(tid)
    }
}

pub struct Process {
    pub inner: SpinMutex<ProcInner>,
    // these are private to the process, so p->lock need not be held.
    pub kstack: usize,                      // Virtual address of kernel stack
    pub sz: usize,                          // Size of process memory (bytes)
    pub pagetable: Option<PageTable>,       // User page table
    // trapframe moved to ProcInner for interior mutability
    pub context: Context,                   // swtch() here to run process
    pub ofile: Option<[Arc<File>; NOFILE]>, //[*mut File; NOFILE], // Open files
    // cwd moved to ProcInner for interior mutability
}

impl Process {
    pub fn new(i: usize) -> Self {
        Self {
            inner: SpinMutex::new(ProcInner::new()),
            kstack: KSTACK(i - &(*PROCS) as *const _ as usize),
            sz: 0,
            pagetable: None,
            // trapframe moved to ProcInner
            context: Context::new(),
            ofile: None,
            // cwd moved to ProcInner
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
    pub cwd: Option<Arc<Inode>>,      // Current directory
    pub trapframe: Option<Arc<FrameTracker>>, // data page for trampoline.S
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
            cwd: None,
            trapframe: None,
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
pub fn sleep<'a, T>(chan: usize, g: &mut SpinMutexGuard<'a, T, false>, lk: &'a SpinMutex<T>) {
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
        let mut g = p.inner.lock();
        if matches!(g.state, ProcState::UNUSED) {
            g.pid = allocpid();
            g.state = ProcState::USED;

            // Allocate a trapframe page.
            if let Some(frame) = frame_alloc() {
                g.trapframe = Some(Arc::new(frame));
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

// Placeholder functions for unimplemented features
fn namei(_path: &str) -> Option<Arc<Inode>> {
    // TODO: Implement proper path resolution
    None
}

fn allocpid() -> usize {
    // TODO: Use proper PID allocator from id.rs
    static mut NEXT_PID: usize = 1;
    unsafe {
        let pid = NEXT_PID;
        NEXT_PID += 1;
        pid
    }
}

fn freeproc(_p: &Arc<Process>) {
    // TODO: Implement proper process cleanup
}

#[cfg(all(feature = "test", not(target_os = "none")))]
mod tests {
    use super::*;
    
    /// Test ProcState enum
    #[test]
    fn test_proc_state() {
        // Just verify the enum variants exist and can be compared
        let unused = ProcState::UNUSED;
        let used = ProcState::USED;
        let sleeping = ProcState::SLEEPING;
        let runnable = ProcState::RUNNABLE;
        let running = ProcState::RUNNING;
        let zombie = ProcState::ZOMBIE;
        
        // Test pattern matching (compile-time check)
        match unused {
            ProcState::UNUSED => assert!(true),
            _ => assert!(false),
        }
        
        match runnable {
            ProcState::RUNNABLE => assert!(true),
            _ => assert!(false),
        }
    }
    
    /// Test ProcInner creation and basic fields
    #[test]
    fn test_proc_inner_basic() {
        let inner = ProcInner::new();
        
        assert!(matches!(inner.state, ProcState::UNUSED));
        assert!(inner.parent.is_none());
        assert!(!inner.killed);
        assert_eq!(inner.xstate, 0);
        assert_eq!(inner.pid, 0);
        assert!(inner.cwd.is_none());
        assert!(inner.trapframe.is_none());
    }
    
    /// Test Process creation
    #[test]
    fn test_process_creation() {
        // Note: Process::new takes an index, but it's used to calculate kstack
        // For testing, we'll use index 0
        let process = Process::new(0);
        
        // Verify basic fields are initialized
        assert!(process.pagetable.is_none());
        assert!(process.ofile.is_none());
        // kstack is calculated, just verify it's set
        assert!(process.kstack > 0);
        assert_eq!(process.sz, 0);
        
        // Verify inner state is UNUSED
        let inner = process.inner.lock();
        assert!(matches!(inner.state, ProcState::UNUSED));
    }
    
    /// Test PCBInner methods
    #[test]
    fn test_pcb_inner_methods() {
        let mut inner = PCBInner {
            state: ProcState::USED,
            is_zombie: false,
            memory_set: MemorySet::new_bare(),
            parent: None,
            children: Vec::new(),
            exit_code: 0,
            tasks: Vec::new(),
            task_res_allocator: RecycledAllocator::new(),
        };
        
        // Test alloc_tid
        let tid1 = inner.alloc_tid();
        assert_eq!(tid1, 0);
        
        let tid2 = inner.alloc_tid();
        assert_eq!(tid2, 1);
        
        // Test dealloc_tid
        inner.dealloc_tid(0);
        
        // Should recycle tid 0
        let tid3 = inner.alloc_tid();
        assert_eq!(tid3, 0); // Recycled
        
        let tid4 = inner.alloc_tid();
        assert_eq!(tid4, 2); // Next new one
    }
    
    /// Test Pcb inner_exclusive_access method
    #[test]
    fn test_pcb_inner_access() {
        let pcb = Pcb {
            pid: Pid::new(),
            inner: SpinMutex::new(PCBInner {
                state: ProcState::USED,
                is_zombie: false,
                memory_set: MemorySet::new_bare(),
                parent: None,
                children: Vec::new(),
                exit_code: 0,
                tasks: Vec::new(),
                task_res_allocator: RecycledAllocator::new(),
            }),
        };
        
        // Test that we can get exclusive access
        let mut guard = pcb.inner_exclusive_access();
        assert!(matches!(guard.state, ProcState::USED));
        
        // Test we can modify through the guard
        guard.exit_code = 42;
        assert_eq!(guard.exit_code, 42);
    }
}
