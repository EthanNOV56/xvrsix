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

struct SpinMutexInner<T, const G: bool> {
    pub locked: AtomicBool,
    inner: UnsafeCell<T>,
    _marker: PhantomData<*mut ()>,
}

unsafe impl<T: Send, const G: bool> Send for SpinMutexInner<T, G> {}
unsafe impl<T: Send, const G: bool> Sync for SpinMutexInner<T, G> {}

pub struct SpinMutexGuard<'a, T, const G: bool> {
    mutex: &'a SpinMutexInner<T, G>,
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

impl<T, const G: bool> SpinMutexInner<T, G> {
    pub fn new(inner: T) -> Self {
        // debugln("mutex new");
        SpinMutexInner {
            locked: AtomicBool::new(false),
            inner: UnsafeCell::new(inner),
            _marker: PhantomData,
        }
    }
}

impl<T, const G: bool> Deref for SpinMutexGuard<'_, T, G> {
    type Target = T;

    fn deref(&self) -> &T {
        unsafe { &*self.mutex.inner.get() }
    }
}

impl<T, const G: bool> DerefMut for SpinMutexGuard<'_, T, G> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.mutex.inner.get() }
    }
}

trait Mutex<T, const G: bool> {
    fn lock(&self) -> SpinMutexGuard<'_, T, G>;
    // fn unlock(&self) {}
    unsafe fn exclusive(&self) -> &mut T {
        unsafe { &mut *self.inner.get() }
    }
}

impl<T, const G: bool> Mutex<T, G> for SpinMutexInner<T, true> {
    // Acquire the lock.
    // Loops (spins) until the lock is acquired.
    fn lock(&self) -> SpinMutexGuard<'_, T, G> {
        // Life is short, I use Rust
        while self
            .locked
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::Relaxed)
            .is_err()
        {
            core::hint::spin_loop();
        }
        SpinMutexGuard { mutex: self }
    }

    unsafe fn exclusive(&self) -> &mut T {
        panic!("not a chance");
    }
}

impl<T> Drop for SpinMutexGuard<'_, T, true> {
    fn drop(&mut self) {
        self.mutex.locked.store(false, Ordering::SeqCst);
    }
}

impl<T, const G: bool> Mutex<T, G> for SpinMutexInner<T, false> {
    // Acquire the lock.
    // Loops (spins) until the lock is acquired.
    fn lock(&self) -> SpinMutexGuard<'_, T, G> {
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
}

impl<T> Drop for SpinMutexGuard<'_, T, false> {
    fn drop(&mut self) {
        self.mutex.locked.store(false, Ordering::Release);
        pop_off();
    }
}

pub type SpinMutex<T> = SpinMutexInner<T, false>;
pub type GlobalMutex<T> = SpinMutexInner<T, true>;
