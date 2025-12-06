use core::sync::atomic::AtomicUsize;

pub struct Channel(AtomicUsize);

impl Default for Channel {
    fn default() -> Self {
        Self(AtomicUsize::new(0))
    }
}

impl Channel {
    pub fn new(ptr: AtomicUsize) -> Self {
        Self(ptr)
    }

    pub fn is_none(&self) -> bool {
        self.0.load(core::sync::atomic::Ordering::Acquire) == 0
    }

    pub fn set(&mut self, ptr: usize) {
        self.0.store(ptr, core::sync::atomic::Ordering::Relaxed);
    }

    pub fn set_none(&mut self) {
        self.set(0);
    }
}
