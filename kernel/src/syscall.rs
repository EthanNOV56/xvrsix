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
    // 首先尝试 SBI 关机
    sbi_shutdown();
    
    // 如果 SBI 关机失败，回退到测试设备
    test_device_shutdown();
}

/// 使用 SBI 系统重置扩展关机
fn sbi_shutdown() -> ! {
    use crate::console::uart::uartputc_sync;
    
    uartputc_sync(b'\n');
    uartputc_sync(b'S');
    uartputc_sync(b'B');
    uartputc_sync(b'I');
    uartputc_sync(b' ');
    uartputc_sync(b's');
    uartputc_sync(b'h');
    uartputc_sync(b'u');
    uartputc_sync(b't');
    uartputc_sync(b'd');
    uartputc_sync(b'o');
    uartputc_sync(b'w');
    uartputc_sync(b'n');
    uartputc_sync(b'\n');
    
    // 尝试多种 SBI 关机方法
    
    // 方法1: SBI 系统重置扩展 (SRST)
    // extension_id = 0x53525354 ("SRST")
    // function_id = 0 (system_reset)
    uartputc_sync(b'1');
    unsafe {
        core::arch::asm!(
            "li a7, 0x53525354",
            "li a6, 0",
            "li a0, 0",
            "li a1, 0",
            "ecall",
        );
    }
    
    // 短暂延迟
    for _ in 0..10000 {
        core::hint::spin_loop();
    }
    
    // 方法2: 传统 SBI 关机
    uartputc_sync(b'2');
    unsafe {
        core::arch::asm!(
            "li a7, 0x0",
            "li a6, 0x0",
            "li a0, 0x0",
            "ecall",
        );
    }
    
    // 短暂延迟
    for _ in 0..10000 {
        core::hint::spin_loop();
    }
    
    // 方法3: 另一种尝试
    uartputc_sync(b'3');
    unsafe {
        core::arch::asm!(
            "li a7, 8",
            "li a6, 0",
            "ecall",
        );
    }
    
    uartputc_sync(b'F');
    uartputc_sync(b'a');
    uartputc_sync(b'i');
    uartputc_sync(b'l');
    uartputc_sync(b'e');
    uartputc_sync(b'd');
    uartputc_sync(b'\n');
    
    // SBI 关机失败，继续执行测试设备关机
    test_device_shutdown();
}

/// 回退到测试设备关机
fn test_device_shutdown() -> ! {
    use crate::console::uart::uartputc_sync;
    
    const VIRT_TEST: usize = 0x100000;
    
    uartputc_sync(b'T');
    uartputc_sync(b'e');
    uartputc_sync(b's');
    uartputc_sync(b't');
    uartputc_sync(b' ');
    uartputc_sync(b'd');
    uartputc_sync(b'e');
    uartputc_sync(b'v');
    uartputc_sync(b'i');
    uartputc_sync(b'c');
    uartputc_sync(b'e');
    uartputc_sync(b'\n');
    
    // 尝试标准关机值
    for &val in &[0x5555u32, 0x7777u32, 0x3333u32] {
        unsafe {
            core::ptr::write_volatile(VIRT_TEST as *mut u32, val);
            core::arch::asm!("fence");
        }
        for _ in 0..20000 {
            core::hint::spin_loop();
        }
    }
    
    uartputc_sync(b'N');
    uartputc_sync(b'o');
    uartputc_sync(b' ');
    uartputc_sync(b's');
    uartputc_sync(b'h');
    uartputc_sync(b'u');
    uartputc_sync(b't');
    uartputc_sync(b'd');
    uartputc_sync(b'o');
    uartputc_sync(b'w');
    uartputc_sync(b'n');
    uartputc_sync(b'\n');
    
    loop {
        unsafe { core::arch::asm!("wfi") };
    }
}
