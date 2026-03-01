enum SyscallNum {
    SysFork,
    SysExit,
    SysWait,
    SysPipe,
    SysRead,
    SysKill,
    SysExec,
    StsFstat,
    SysChdir,
    SysDup,
    SysGetpid,
    SysSbrk,
    SysSleep,
    SysUptime,
    SysOpen,
    SysWrite,
    SysMknod,
    SysUnlink,
    SysLink,
    SysMkdir,
    SysClose,
}

const SYSCALL_EXIT: usize = 93;
const SYSCALL_WRITE: usize = 64;

fn syscall(id: usize, args: [usize; 3]) -> isize {
    let mut ret;
    unsafe {
        core::arch::asm!(
            "ecall",
            inlateout("x10") args[0] => ret,
            in("x11") args[1],
            in("x12") args[2],
            in("x17") id,
        );
    }
    ret
}

pub fn sys_exit(xstate: i32) -> isize {
    syscall(SYSCALL_EXIT, [xstate as usize, 0, 0])
}

pub fn sys_write(fd: usize, buffer: &[u8]) -> isize {
    syscall(SYSCALL_WRITE, [fd, buffer.as_ptr() as usize, buffer.len()])
}

pub fn shutdown() -> ! {
    use crate::console::uart::uartputc_sync;
    
    const VIRT_TEST: usize = 0x100000;
    
    // 简单调试输出
    uartputc_sync(b'\n');
    uartputc_sync(b'[');
    uartputc_sync(b'S');
    uartputc_sync(b'h');
    uartputc_sync(b'u');
    uartputc_sync(b't');
    uartputc_sync(b'd');
    uartputc_sync(b'o');
    uartputc_sync(b'w');
    uartputc_sync(b'n');
    uartputc_sync(b']');
    uartputc_sync(b'\n');
    
    // 根据 QEMU virt 机器文档，测试设备在 0x100000
    // 写入 0x5555 会导致关机（退出码 0）
    // 写入 0x7777 会导致关机（退出码 1）
    
    uartputc_sync(b'T');
    uartputc_sync(b'r');
    uartputc_sync(b'y');
    uartputc_sync(b'i');
    uartputc_sync(b'n');
    uartputc_sync(b'g');
    uartputc_sync(b' ');
    uartputc_sync(b'0');
    uartputc_sync(b'x');
    uartputc_sync(b'5');
    uartputc_sync(b'5');
    uartputc_sync(b'5');
    uartputc_sync(b'5');
    uartputc_sync(b'.');
    uartputc_sync(b'.');
    uartputc_sync(b'.');
    uartputc_sync(b'\n');
    
    // 尝试标准关机值 0x5555
    unsafe {
        // 使用 32 位写入
        core::ptr::write_volatile(VIRT_TEST as *mut u32, 0x5555u32);
        // 内存屏障，确保写入完成
        core::arch::asm!("fence iorw, iorw");
    }
    
    // 等待一段时间让 QEMU 处理
    for _ in 0..50000 {
        core::hint::spin_loop();
    }
    
    uartputc_sync(b'N');
    uartputc_sync(b'o');
    uartputc_sync(b' ');
    uartputc_sync(b'r');
    uartputc_sync(b'e');
    uartputc_sync(b's');
    uartputc_sync(b'p');
    uartputc_sync(b'o');
    uartputc_sync(b'n');
    uartputc_sync(b's');
    uartputc_sync(b'e');
    uartputc_sync(b',');
    uartputc_sync(b' ');
    uartputc_sync(b't');
    uartputc_sync(b'r');
    uartputc_sync(b'y');
    uartputc_sync(b' ');
    uartputc_sync(b'0');
    uartputc_sync(b'x');
    uartputc_sync(b'7');
    uartputc_sync(b'7');
    uartputc_sync(b'7');
    uartputc_sync(b'7');
    uartputc_sync(b'\n');
    
    // 尝试另一个关机值 0x7777
    unsafe {
        core::ptr::write_volatile(VIRT_TEST as *mut u32, 0x7777u32);
        core::arch::asm!("fence iorw, iorw");
    }
    
    // 等待
    for _ in 0..50000 {
        core::hint::spin_loop();
    }
    
    uartputc_sync(b'S');
    uartputc_sync(b't');
    uartputc_sync(b'i');
    uartputc_sync(b'l');
    uartputc_sync(b'l');
    uartputc_sync(b' ');
    uartputc_sync(b'n');
    uartputc_sync(b'o');
    uartputc_sync(b' ');
    uartputc_sync(b'r');
    uartputc_sync(b'e');
    uartputc_sync(b's');
    uartputc_sync(b'p');
    uartputc_sync(b'o');
    uartputc_sync(b'n');
    uartputc_sync(b's');
    uartputc_sync(b'e');
    uartputc_sync(b'.');
    uartputc_sync(b'\n');
    uartputc_sync(b'H');
    uartputc_sync(b'a');
    uartputc_sync(b'l');
    uartputc_sync(b't');
    uartputc_sync(b'i');
    uartputc_sync(b'n');
    uartputc_sync(b'g');
    uartputc_sync(b'.');
    uartputc_sync(b'.');
    uartputc_sync(b'.');
    uartputc_sync(b'\n');
    
    // 如果仍未关机，永久等待
    loop {
        unsafe { core::arch::asm!("wfi") };
    }
}
