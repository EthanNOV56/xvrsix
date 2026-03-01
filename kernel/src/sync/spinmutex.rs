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

pub struct SpinMutexInner<T, const G: bool> {
    pub locked: AtomicBool,
    pub inner: UnsafeCell<T>,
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

pub trait Mutex<T, const G: bool> {
    fn lock(&self) -> SpinMutexGuard<'_, T, G>;
    // fn unlock(&self) {}
    unsafe fn exclusive(&self) -> &mut T {
        unimplemented!("exclusive() not implemented for this mutex type")
    }
}

impl<T> Mutex<T, true> for SpinMutexInner<T, true> {
    // Acquire the lock.
    // Loops (spins) until the lock is acquired.
    fn lock(&self) -> SpinMutexGuard<'_, T, true> {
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

impl<T, const G: bool> Drop for SpinMutexGuard<'_, T, G> {
    fn drop(&mut self) {
        if G {
            // Global mutex (G = true)
            self.mutex.locked.store(false, Ordering::SeqCst);
        } else {
            // Normal spin mutex (G = false)
            self.mutex.locked.store(false, Ordering::Release);
            pop_off();
        }
    }
}

impl<T> Mutex<T, false> for SpinMutexInner<T, false> {
    // Acquire the lock.
    // Loops (spins) until the lock is acquired.
    fn lock(&self) -> SpinMutexGuard<'_, T, false> {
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
    
    unsafe fn exclusive(&self) -> &mut T {
        // 注意：这个方法不安全，调用者必须确保已经持有锁
        unsafe { &mut *self.inner.get() }
    }
}

pub type SpinMutex<T> = SpinMutexInner<T, false>;
pub type GlobalMutex<T> = SpinMutexInner<T, true>;

#[cfg(all(feature = "test", not(target_os = "none")))]
mod tests {
    use super::*;
    
    /// Test basic spin mutex functionality
    #[test]
    fn test_spin_mutex_basic() {
        let mutex: SpinMutex<u32> = SpinMutex::new(42);
        
        {
            let guard = mutex.lock();
            assert_eq!(*guard, 42);
            // Guard automatically unlocks when dropped
        }
        
        // Can lock again after unlock
        {
            let mut guard = mutex.lock();
            *guard = 100;
            assert_eq!(*guard, 100);
        }
        
        // Verify the value was updated
        {
            let guard = mutex.lock();
            assert_eq!(*guard, 100);
        }
    }
    
    /// Test global mutex functionality
    #[test]
    fn test_global_mutex_basic() {
        let mutex: GlobalMutex<String> = GlobalMutex::new(String::from("test"));
        
        {
            let guard = mutex.lock();
            assert_eq!(*guard, "test");
        }
        
        {
            let mut guard = mutex.lock();
            guard.push_str(" updated");
            assert_eq!(*guard, "test updated");
        }
        
        {
            let guard = mutex.lock();
            assert_eq!(*guard, "test updated");
        }
    }
    
    /// Test mutex mutual exclusion (simulated)
    #[test]
    fn test_mutex_mutual_exclusion() {
        use std::sync::Arc;
        use std::thread;
        
        let counter = Arc::new(SpinMutex::new(0));
        let mut handles = vec![];
        
        // Spawn 10 threads that each increment the counter 100 times
        for _ in 0..10 {
            let counter = Arc::clone(&counter);
            handles.push(thread::spawn(move || {
                for _ in 0..100 {
                    let mut guard = counter.lock();
                    *guard += 1;
                }
            }));
        }
        
        // Wait for all threads to complete
        for handle in handles {
            handle.join().unwrap();
        }
        
        // Counter should be 10 * 100 = 1000
        let guard = counter.lock();
        assert_eq!(*guard, 1000);
    }
    
    /// Test that mutex guard implements Deref and DerefMut
    #[test]
    fn test_mutex_guard_deref() {
        let mutex: SpinMutex<Vec<i32>> = SpinMutex::new(vec![1, 2, 3]);
        
        {
            let guard = mutex.lock();
            // Test Deref
            assert_eq!(guard.len(), 3);
            assert_eq!(guard[0], 1);
        }
        
        {
            let mut guard = mutex.lock();
            // Test DerefMut
            guard.push(4);
            assert_eq!(guard.len(), 4);
            assert_eq!(guard[3], 4);
        }
    }
}
