use core::panic::PanicInfo;

use crate::syscall::shutdown;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // if let Some(loc) = info.location() {
    //     println!(
    //         "[kernel] Panicked at {}:{} {}",
    //         loc.file(),
    //         loc.line(),
    //         info.message()
    //     );
    // } else {
    //     println!("[kernel] Panicked: {}", info.message());
    // }
    shutdown()
}
