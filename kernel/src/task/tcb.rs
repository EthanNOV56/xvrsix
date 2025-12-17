use alloc::sync::Weak;

use crate::{sync::spinmutex::SpinMutex, task::pcb::PCB};

pub struct TCB {
    pub proc: Weak<PCB>,
    pub kstack: KernelStack,
    pub inner: SpinMutex<TCBInner>,
}

struct TCBInner;
