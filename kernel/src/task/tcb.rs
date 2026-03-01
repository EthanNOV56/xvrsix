use crate::{
    mm::addr::PhysPageNum,
    sync::spinmutex::SpinMutex,
    task::{
        context::Context,
        id::{KernelStack, TaskUserRsc},
        pcb::{Pcb, ProcState},
    },
};

use alloc::sync::Weak;

pub struct Tcb {
    pub proc: Weak<Pcb>,
    pub kstack: KernelStack,
    pub inner: SpinMutex<TCBInner>,
}

pub struct TCBInner {
    pub rsc: Option<TaskUserRsc>,
    /// The physical page number of the frame where the trap context is placed
    pub trap_cx_ppn: PhysPageNum,
    /// Save task context
    pub task_cx: Context,

    /// Maintain the execution status of the current process
    pub task_status: ProcState,
    /// It is set when active exit or execution error occurs
    pub exit_code: Option<i32>,
}
