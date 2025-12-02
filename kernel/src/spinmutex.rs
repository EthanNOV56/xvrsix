use core::{marker::PhantomData, sync::atomic::AtomicBool};

pub struct SpinMutex<T> {
    locked: AtomicBool,
    _t: PhantomData<T>,
}

unsafe impl<T> Sync for SpinMutex<T> where T: Send {}
unsafe impl<T> Send for SpinMutex<T> where T: Send {}
