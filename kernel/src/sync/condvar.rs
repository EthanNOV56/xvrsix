use alloc::collections::vec_deque::VecDeque;
use core::sync::atomic::AtomicBool;

pub struct CondVar {
    pub cond: AtomicBool,
    pub waiters: VecDeque<()>,
}
