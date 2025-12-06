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

    #[inline]
    pub fn is(&self, v: usize) -> bool {
        self.0.load(core::sync::atomic::Ordering::Acquire) == v
    }

    #[inline]
    pub fn is_none(&self) -> bool {
        self.is(0)
    }

    #[inline]
    pub fn set(&mut self, v: usize) {
        self.0.store(v, core::sync::atomic::Ordering::Relaxed);
    }

    #[inline]
    pub fn set_none(&mut self) {
        self.set(0);
    }
}
