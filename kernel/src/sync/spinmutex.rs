//TODO: fix unsafe and panic here.

use core::{
    cell::UnsafeCell,
    marker::PhantomData,
    ops::{Deref, DerefMut},
    sync::atomic::{AtomicBool, Ordering},
};

use crate::{
    riscv::device::{intr_get, intr_off, intr_on},
    task::cpu::my_cpu,
};

pub struct SpinMutex<T> {
    pub locked: AtomicBool,
    inner: UnsafeCell<T>,
    _marker: PhantomData<*mut ()>,
}

pub struct SpinMutexGuard<'a, T> {
    mutex: &'a SpinMutex<T>,
}

fn push_off() {
    let old = intr_get();
    intr_off();
    let cpu = my_cpu();
    if cpu.intr_depth.fetch_add(1, Ordering::Acquire) == 0 {
        cpu.intr_ena.store(old, Ordering::Relaxed);
    }
}

fn pop_off() {
    let cpu = my_cpu();
    if intr_get() {
        panic!("pop_off - interruptible");
    }

    match cpu.intr_depth.fetch_sub(1, Ordering::SeqCst) {
        0 => panic!("pop_off"),
        1 => {
            if cpu.intr_ena.load(Ordering::Relaxed) {
                intr_on();
            }
        }
        _ => {}
    }
}

impl<T> SpinMutex<T> {
    // fn holding(&self) -> bool {
    //     self.locked
    //         .fetch_and(self.cpu == mycpu(), Ordering::Acquire)
    // }
}

impl<T> SpinMutex<T> {
    pub const fn new(inner: T) -> Self {
        SpinMutex {
            locked: AtomicBool::new(false),
            inner: UnsafeCell::new(inner),
            _marker: PhantomData,
        }
    }

    // Acquire the lock.
    // Loops (spins) until the lock is acquired.
    pub fn lock(&self) -> SpinMutexGuard<T> {
        push_off(); // disable interrupts to avoid deadlock.
        // if self.holding() {
        //     panic!("lock");
        // }

        // Life is short, I use Rust
        while self
            .locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            unsafe { core::arch::asm!("pause") }
        }

        // Record info about lock acquisition for holding() and debugging.
        // unsafe {
        //     let mut_self = self as *const SpinMutex<T> as *mut SpinMutex<T>;
        //     (*mut_self).cpu = mycpu();
        // }
        SpinMutexGuard { mutex: self }
    }
}

impl<T> Drop for SpinMutexGuard<'_, T> {
    fn drop(&mut self) {
        // if !self.mutex.holding() {
        //     panic!("unlock");
        // }

        // unsafe {
        //     let mut_self = self.mutex as *const SpinMutex<T> as *mut SpinMutex<T>;
        //     (*mut_self).cpu = ptr::null_mut();
        // }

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
