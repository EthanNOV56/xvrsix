use crate::{
    sync::{
        channel::Channel,
        spinmutex::{Mutex, SpinMutex},
    },
    task::pcb::{sleep, wake_all},
};

use alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

// Long-term locks for processes
pub struct SleepMutex<T> {
    locked: AtomicBool,
    mutex: SpinMutex<T>,
}

pub struct SleepMutexGuard<'a, T> {
    inner: &'a SleepMutex<T>,
}

impl<T> SleepMutex<T> {
    pub fn new(inner: T) -> Self {
        SleepMutex {
            locked: AtomicBool::new(false),
            mutex: SpinMutex::new(inner),
        }
    }

    pub fn lock(&self) -> SleepMutexGuard<'_, T> {
        let mut g = self.mutex.lock();
        while self
            .locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            sleep(self as *const _ as _, &mut g, &self.mutex);
        }
        SleepMutexGuard { inner: self }
    }
}

impl<T> Drop for SleepMutexGuard<'_, T> {
    fn drop(&mut self) {
        let _ = self.inner.mutex.lock();
        self.inner.locked.store(false, Ordering::Release);
        wake_all(self as *mut _ as usize);
    }
}
