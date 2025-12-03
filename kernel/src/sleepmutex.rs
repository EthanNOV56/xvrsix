use crate::SpinMutex;

use core::sync::atomic::{AtomicBool, Ordering};

// Long-term locks for processes
pub struct SleepMutex<T> {
    locked: AtomicBool,
    mutex: SpinMutex<T>,

    // For debugging:
    name: [u8; 16], // Name of lock.
    pid: i32,       // Process holding lock
}

struct SleepMutexGuard<'a, T> {
    inner: &'a SleepMutex<T>,
}

impl<T> SleepMutex<T> {
    fn holding(&self) -> bool {
        let _ = self.mutex.lock();
        self.locked
            .fetch_and(self.pid == myproc().pid, Ordering::Acquire)
    }
}

impl<T> SleepMutex<T> {
    pub fn new(inner: T, name: [u8; 16]) -> Self {
        SleepMutex {
            locked: AtomicBool::new(false),
            mutex: SpinMutex::new(inner, "sleep mutex".as_bytes().into()),
            name,
            pid: 0,
        }
    }

    pub fn lock(&self) -> SleepMutexGuard<T> {
        let _ = self.mutex.lock();
        while self
            .locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            sleep();
        }
        self.pid = myproc().pid;
        SleepMutexGuard { inner: self }
    }
}

impl<T> Drop for SleepMutexGuard<'_, T> {
    fn drop(&mut self) {
        let _ = self.inner.mutex.lock();
        self.inner.locked.store(false, Ordering::Release);
        self.inner.pid = 0;
        wakeup(self);
    }
}
