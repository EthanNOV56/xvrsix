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
    const VIRT_TEST: *mut u32 = 0x100000 as *mut u32;
    unsafe {
        core::ptr::write_volatile(VIRT_TEST, 0x5555);
    }
    loop {
        unsafe { core::arch::asm!("wfi") };
    }
}
