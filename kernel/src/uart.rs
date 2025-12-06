const UART_BASE: usize = 0x10000000;

// 检查发送缓冲区是否为空
unsafe fn is_transmit_ready() -> bool {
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

pub fn print(s: &str) {
    for c in s.bytes() {
        putchar(c);
    }
}

pub fn println(s: &str) {
    print(s);
    putchar(b'\n');
}
