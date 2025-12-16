use crate::config::KERNEL_HEAP_SIZE;

use buddy_system_allocator::LockedHeap;
use lazy_static::lazy_static;

#[global_allocator]
static HEAP_ALLOCATOR: LockedHeap<32> = LockedHeap::empty();

lazy_static! {
    static ref HEAP_SPACE: [u8; KERNEL_HEAP_SIZE] = [0; KERNEL_HEAP_SIZE];
}

#[alloc_error_handler]
pub fn handle_alloc_error(layout: core::alloc::Layout) -> ! {
    panic!("Heap allocation error, layout = {:?}", layout);
}

pub fn init() {
    // println!("addr of heap: {:p}", HEAP_SPACE.as_ptr());
    // println!("Initializing heap allocator...");
    unsafe {
        HEAP_ALLOCATOR
            .lock()
            .init(HEAP_SPACE.as_ptr() as usize, KERNEL_HEAP_SIZE);
    }
    // println!("Heap allocator initialized");
}
