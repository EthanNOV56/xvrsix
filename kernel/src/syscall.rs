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
    
    uartputc_sync(b'\n');
    uartputc_sync(b'K');
    uartputc_sync(b'e');
    uartputc_sync(b'r');
    uartputc_sync(b'n');
    uartputc_sync(b'e');
    uartputc_sync(b'l');
    uartputc_sync(b' ');
    uartputc_sync(b'h');
    uartputc_sync(b'a');
    uartputc_sync(b'l');
    uartputc_sync(b't');
    uartputc_sync(b'\n');
    
    // 首先尝试测试设备关机（根据OpenSBI信息）
    test_device_shutdown();
    
    // 如果测试设备关机失败，尝试SBI关机
    sbi_shutdown();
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
    
    // 尝试多种SBI关机方法
    let methods = [
        // (extension, function, arg0, arg1, description)
        (0x53525354u64, 0u64, 0u64, 0u64, "SRST shutdown"),
        (0x53525354u64, 0u64, 1u64, 0u64, "SRST reboot"),
        (0x0u64, 0x0u64, 0u64, 0u64, "legacy shutdown"),
        (0x1u64, 0x0u64, 0u64, 0u64, "console putchar test"),
    ];
    
    for (i, &(ext, func, arg0, arg1, _desc)) in methods.iter().enumerate() {
        uartputc_sync(b'M');
        uartputc_sync(b'0' + i as u8);
        uartputc_sync(b':');
        
        let mut ret: isize = -1;
        unsafe {
            core::arch::asm!(
                "ecall",
                in("a7") ext,
                in("a6") func,
                in("a0") arg0,
                in("a1") arg1,
                lateout("a0") ret,
            );
        }
        
        // 输出返回值
        uartputc_sync(b'R');
        uartputc_sync(b'=');
        if ret >= 0 && ret <= 9 {
            uartputc_sync(b'0' + ret as u8);
        } else if ret == -1 {
            uartputc_sync(b'-');
            uartputc_sync(b'1');
        } else {
            uartputc_sync(b'?');
        }
        uartputc_sync(b' ');
        
        // 短暂延迟
        for _ in 0..20000 {
            core::hint::spin_loop();
        }
    }
    
    uartputc_sync(b'\n');
    uartputc_sync(b'A');
    uartputc_sync(b'l');
    uartputc_sync(b'l');
    uartputc_sync(b' ');
    uartputc_sync(b'S');
    uartputc_sync(b'B');
    uartputc_sync(b'I');
    uartputc_sync(b' ');
    uartputc_sync(b'f');
    uartputc_sync(b'a');
    uartputc_sync(b'i');
    uartputc_sync(b'l');
    uartputc_sync(b'e');
    uartputc_sync(b'd');
    uartputc_sync(b'\n');
    
    loop {
        unsafe { core::arch::asm!("wfi") };
    }
}

/// 回退到测试设备关机
fn test_device_shutdown() -> ! {
    use crate::console::uart::uartputc_sync;
    
    // 可能的测试设备地址
    let test_addresses = [
        0x100000usize,  // 标准测试设备地址
        0x000000usize,  // 可能的重映射地址
        0x200000usize,  // 其他可能地址
    ];
    
    // 可能的关机值
    let test_values = [
        0x5555u32,  // 标准关机
        0x7777u32,  // 重启  
        0x3333u32,  // 其他可能值
        0x0000u32,
        0xffffu32,
        0x1234u32,
        0x4321u32,
    ];
    
    uartputc_sync(b'\n');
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
    
    for (addr_idx, &addr) in test_addresses.iter().enumerate() {
        uartputc_sync(b'A');
        uartputc_sync(b'0' + addr_idx as u8);
        uartputc_sync(b':');
        
        for (val_idx, &val) in test_values.iter().enumerate() {
            // 输出测试信息
            if val_idx > 0 {
                uartputc_sync(b' ');
            }
            uartputc_sync(b'V');
            uartputc_sync(b'0' + val_idx as u8);
            uartputc_sync(b'=');
            
            // 尝试32位写入
            unsafe {
                core::ptr::write_volatile(addr as *mut u32, val);
                core::arch::asm!("fence");
            }
            
            // 短暂等待
            for _ in 0..10000 {
                core::hint::spin_loop();
            }
            
            // 尝试64位写入
            unsafe {
                core::ptr::write_volatile(addr as *mut u64, val as u64);
                core::arch::asm!("fence");
            }
            
            // 短暂等待
            for _ in 0..10000 {
                core::hint::spin_loop();
            }
        }
        
        uartputc_sync(b'\n');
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
    
    // 所有尝试都失败，进入无限循环
    uartputc_sync(b'A');
    uartputc_sync(b'l');
    uartputc_sync(b'l');
    uartputc_sync(b' ');
    uartputc_sync(b'f');
    uartputc_sync(b'a');
    uartputc_sync(b'i');
    uartputc_sync(b'l');
    uartputc_sync(b'e');
    uartputc_sync(b'd');
    uartputc_sync(b'\n');
    
    loop {
        unsafe { core::arch::asm!("wfi") };
    }
}
