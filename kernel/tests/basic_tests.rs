//! Basic integration tests for xvrsix kernel modules
//! These tests run in a standard library environment and test the logic
//! of kernel components.

// Note: This file is compiled only when building for tests
// It requires the kernel to be built with the "std" feature

#![cfg(test)]

/// Test that the kernel modules can be imported
#[test]
fn test_module_imports() {
    // Just importing these modules verifies they can compile
    use kernel::mm::frame::StackFrameAllocator;
    use kernel::mm::addr::{PhysAddr, PhysPageNum};
    use kernel::sync::spinmutex::SpinMutex;
    use kernel::task::pcb::ProcState;
    
    // Create instances to verify they work
    let _allocator = StackFrameAllocator::new();
    let _addr = PhysAddr(0x1000);
    let _ppn = PhysPageNum(1);
    let _mutex: SpinMutex<u32> = SpinMutex::new(42);
    let _state = ProcState::UNUSED;
    
    assert!(true); // Just to have an assertion
}

/// Test address conversions (simple logic test)
#[test]
fn test_address_logic() {
    use kernel::mm::addr::PhysAddr;
    use kernel::riscv::page::PAGE_SIZE;
    
    let addr = PhysAddr(0x12345000);
    let ppn = addr.floor();
    
    // Basic math check
    assert_eq!(ppn.0, 0x12345000 / PAGE_SIZE);
    assert_eq!(addr.page_offset(), 0);
}

/// Test frame allocator logic (without actual allocation)
#[test]
fn test_frame_allocator_logic() {
    use kernel::mm::frame::StackFrameAllocator;
    use kernel::mm::addr::PhysPageNum;
    
    let mut allocator = StackFrameAllocator::new();
    allocator.init(PhysPageNum(10), PhysPageNum(15));
    
    // Should allocate 5 frames
    for i in 10..15 {
        let frame = allocator.alloc();
        assert!(frame.is_some());
        assert_eq!(frame.unwrap().0, i);
    }
    
    // Should be empty now
    assert!(allocator.alloc().is_none());
}