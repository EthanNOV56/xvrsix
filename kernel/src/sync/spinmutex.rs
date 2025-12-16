//TODO: fix unsafe and panic here.

use core::{
    cell::UnsafeCell,
    marker::PhantomData,
    ops::{Deref, DerefMut},
    sync::atomic::{AtomicBool, Ordering},
};

use crate::{
    console::uart::println,
    dbg::debugln,
    riscv::device::{intr_get, intr_off, intr_on},
    task::cpu::curr_cpu,
};

pub struct SpinMutex<T> {
    pub locked: AtomicBool,
    inner: UnsafeCell<T>,
    _marker: PhantomData<*mut ()>,
}

unsafe impl<T: Send> Send for SpinMutex<T> {}
unsafe impl<T: Send> Sync for SpinMutex<T> {}

pub struct SpinMutexGuard<'a, T> {
    mutex: &'a SpinMutex<T>,
}

pub fn push_off() {
    let old = intr_get();

    // disable interrupts to prevent an involuntary context
    // switch while using curr_cpu().
    intr_off();
    let cpu = unsafe { curr_cpu().exclusive() };

    if 0 == cpu.intr_depth {
        cpu.intr_ena = old;
    }

    cpu.intr_depth += 1;
}

pub fn pop_off() {
    let cpu = unsafe { curr_cpu().exclusive() };
    if intr_get() {
        panic!("pop_off - interruptible");
    }
    if cpu.intr_depth < 1 {
        panic!("pop_off");
    }
    cpu.intr_depth -= 1;
    if 0 == cpu.intr_depth && cpu.intr_ena {
        intr_on();
    }
}

impl<T> SpinMutex<T> {
    pub fn new(inner: T) -> Self {
        // debugln("mutex new");
        SpinMutex {
            locked: AtomicBool::new(false),
            inner: UnsafeCell::new(inner),
            _marker: PhantomData,
        }
    }

    // Acquire the lock.
    // Loops (spins) until the lock is acquired.
    pub fn lock(&self) -> SpinMutexGuard<'_, T> {
        push_off(); // disable interrupts to avoid deadlock.
        // Life is short, I use Rust
        while self
            .locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            core::hint::spin_loop();
        }
        SpinMutexGuard { mutex: self }
    }

    pub unsafe fn exclusive(&self) -> &mut T {
        unsafe { &mut *self.inner.get() }
    }
}

impl<T> Drop for SpinMutexGuard<'_, T> {
    fn drop(&mut self) {
        self.mutex.locked.store(false, Ordering::Release);
        pop_off();
    }
}

impl<T> Deref for SpinMutexGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        unsafe { &*self.mutex.inner.get() }
    }
}

impl<T> DerefMut for SpinMutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.mutex.inner.get() }
    }
}
