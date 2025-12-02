use core::sync::atomic::AtomicBool;

use crate::SpinMutex;

// Long-term locks for processes
pub struct SleepMutex<T> {
    locked: AtomicBool,
    lk: SpinMutex<T>,
}
