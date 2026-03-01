#![cfg_attr(not(feature = "std"), no_std)]
#![feature(alloc_error_handler)]
#![allow(unused)]

#[cfg(not(feature = "std"))]
extern crate alloc;

#[macro_use]
pub mod console;
pub mod config;
pub mod fs;
mod lang_items;
pub mod logger;
pub mod mm;
pub mod riscv;
pub mod sync;
pub mod syscall;
pub mod task;
pub mod trap;

#[macro_export]
macro_rules! addr {
    ($sym: ident) => {{
        unsafe extern "C" {
            static $sym: usize;
        }
        core::ptr::addr_of!($sym) as usize
    }};
}

mod dbg {
    const UART_BASE: usize = 0x10000000;

    // 检查发送缓冲区是否为空
    fn is_transmit_ready() -> bool {
        let lsr = (UART_BASE + 5) as *const u8;
        unsafe { (lsr.read_volatile() & 0x20) != 0 }
    }

    pub fn putchar(c: u8) {
        unsafe {
            // 等待发送缓冲区就绪
            while !is_transmit_ready() {
                core::hint::spin_loop();
            }

            let ptr = UART_BASE as *mut u8;
            ptr.write_volatile(c);

            // 小延时确保字符发送完成
            for _ in 0..100 {
                core::hint::spin_loop();
            }
        }
    }

    pub fn debug(s: &str) {
        for c in s.bytes() {
            putchar(c);
        }
    }

    pub fn debugln(s: &str) {
        debug(s);
        putchar(b'\n');
    }
}
