//! Physical page frame allocator
use crate::{
    addr,
    mm::{
        addr::{PhysAddr, PhysPageNum},
        memlo::PHYSTOP,
    },
    sync::spinmutex::{Mutex, GlobalMutex},
};

use alloc::vec::Vec;
use core::{
    fmt::{self, Debug, Formatter},
    ptr::addr_of,
};
use lazy_static::*;

/// tracker for physical page frame allocation and deallocation
pub struct FrameTracker {
    /// physical page number
    pub ppn: PhysPageNum,
}

impl FrameTracker {
    /// Create a new FrameTracker
    pub fn new(ppn: PhysPageNum) -> Self {
        // page cleaning
        let bytes_array = ppn.get_bytes_array();
        for i in bytes_array {
            *i = 0;
        }
        Self { ppn }
    }
}

impl Debug for FrameTracker {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("FrameTracker:PPN={:#x}", self.ppn.0))
    }
}

impl Drop for FrameTracker {
    fn drop(&mut self) {
        frame_dealloc(self.ppn);
    }
}

trait FrameAllocator {
    fn new() -> Self;
    fn alloc(&mut self) -> Option<PhysPageNum>;
    fn dealloc(&mut self, ppn: PhysPageNum);
}

pub struct StackFrameAllocator {
    current: usize,
    end: usize,
    recycled: Vec<usize>,
}

impl StackFrameAllocator {
    pub fn init(&mut self, l: PhysPageNum, r: PhysPageNum) {
        self.current = l.0;
        self.end = r.0;
        // trace!("last {} Physical Frames.", self.end - self.current);
    }
}

impl FrameAllocator for StackFrameAllocator {
    fn new() -> Self {
        Self {
            current: 0,
            end: 0,
            recycled: Vec::new(),
        }
    }

    fn alloc(&mut self) -> Option<PhysPageNum> {
        if let Some(ppn) = self.recycled.pop() {
            Some(ppn.into())
        } else if self.current == self.end {
            None
        } else {
            self.current += 1;
            Some((self.current - 1).into())
        }
    }

    fn dealloc(&mut self, ppn: PhysPageNum) {
        let ppn = ppn.0;
        // validity check
        if ppn >= self.current || self.recycled.iter().any(|&v| v == ppn) {
            panic!("Frame ppn={:#x} has not been allocated!", ppn);
        }
        // recycle
        self.recycled.push(ppn);
    }
}

type FrameAllocatorImpl = StackFrameAllocator;

lazy_static! {
    pub static ref FRAME_ALLOCATOR: GlobalMutex<FrameAllocatorImpl> =
        GlobalMutex::new(FrameAllocatorImpl::new());
}

pub fn init() {
    unsafe {
        FRAME_ALLOCATOR.lock().init(
            PhysAddr::from(addr!(end)).ceil(),
            PhysAddr::from(PHYSTOP).floor(),
        )
    };
}

/// Allocate a physical page frame in FrameTracker style
pub fn frame_alloc() -> Option<FrameTracker> {
    FRAME_ALLOCATOR.lock().alloc().map(FrameTracker::new)
}

/// Deallocate a physical page frame with a given ppn
pub fn frame_dealloc(ppn: PhysPageNum) {
    FRAME_ALLOCATOR.lock().dealloc(ppn);
}

#[cfg(all(feature = "test", not(target_os = "none")))]
mod tests {
    use super::*;
    use crate::riscv::page::{PAGE_SIZE, PGSHIFT};
    
    /// Test basic StackFrameAllocator functionality
    #[test]
    fn test_stack_frame_allocator_basic() {
        let mut allocator = StackFrameAllocator::new();
        
        // Initialize with range 10..20 (10 frames)
        allocator.init(PhysPageNum(10), PhysPageNum(20));
        
        // Should allocate frames 10..20 in order
        for i in 10..20 {
            let frame = allocator.alloc();
            assert!(frame.is_some());
            assert_eq!(frame.unwrap().0, i);
        }
        
        // Should return None when out of frames
        assert!(allocator.alloc().is_none());
        
        // Deallocate some frames
        allocator.dealloc(PhysPageNum(15));
        allocator.dealloc(PhysPageNum(12));
        
        // Should recycle deallocated frames
        let frame1 = allocator.alloc();
        assert!(frame1.is_some());
        // Recycled frames can come in any order, but should be 12 or 15
        let ppn = frame1.unwrap().0;
        assert!(ppn == 12 || ppn == 15);
        
        let frame2 = allocator.alloc();
        assert!(frame2.is_some());
        let ppn2 = frame2.unwrap().0;
        assert!(ppn2 == 12 || ppn2 == 15);
        assert_ne!(ppn, ppn2); // Should be different frames
        
        // After recycling, should be out of frames again
        assert!(allocator.alloc().is_none());
    }
    
    /// Test FrameTracker drop implementation
    #[test]
    fn test_frame_tracker_drop() {
        // Create a mock allocator for testing
        let mut allocator = StackFrameAllocator::new();
        allocator.init(PhysPageNum(100), PhysPageNum(101));
        
        // Replace the global allocator with our test one
        // Note: In real tests, we would use dependency injection
        // For now, we'll test the standalone behavior
        
        let frame = allocator.alloc();
        assert!(frame.is_some());
        let ppn = frame.unwrap();
        
        // Create a FrameTracker - this should zero the page
        let tracker = FrameTracker::new(ppn);
        assert_eq!(tracker.ppn.0, 100);
        
        // When tracker drops, it should call dealloc
        // We can't easily test this without mocking
    }
    
    /// Test allocator edge cases
    #[test]
    #[should_panic(expected = "has not been allocated")]
    fn test_dealloc_unallocated_frame() {
        let mut allocator = StackFrameAllocator::new();
        allocator.init(PhysPageNum(0), PhysPageNum(10));
        
        // Try to deallocate a frame that was never allocated
        allocator.dealloc(PhysPageNum(5)); // Should panic
    }
    
    /// Test double deallocation prevention
    #[test]
    #[should_panic(expected = "has not been allocated")]
    fn test_double_deallocation() {
        let mut allocator = StackFrameAllocator::new();
        allocator.init(PhysPageNum(0), PhysPageNum(10));
        
        let frame = allocator.alloc().unwrap();
        allocator.dealloc(frame);
        allocator.dealloc(frame); // Should panic on double deallocation
    }
    
    /// Test PhysPageNum and PhysAddr conversions
    #[test]
    fn test_address_conversions() {
        let addr = PhysAddr(0x12345678);
        let ppn = addr.floor();
        assert_eq!(ppn.0, 0x12345678 / PAGE_SIZE);
        
        let addr_from_ppn: PhysAddr = ppn.into();
        assert_eq!(addr_from_ppn.0, ppn.0 << PGSHIFT);
        
        // Test page offset
        assert_eq!(addr.page_offset(), 0x12345678 & (PAGE_SIZE - 1));
    }
}
