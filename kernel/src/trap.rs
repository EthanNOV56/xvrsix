use crate::{
    addr,
    console::uart::uartputc_sync,
    riscv::supervisor::{r_scause, r_sepc, r_sip, r_sstatus, w_sepc, w_sip, w_stvec},
    sync::spinmutex::SpinMutex,
};

use lazy_static::lazy_static;

use core::{arch::naked_asm, sync::atomic::AtomicUsize};

lazy_static! {
    static ref TICKS: AtomicUsize = AtomicUsize::new(0);
}

#[unsafe(naked)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kernelvec() -> ! {
    naked_asm!(
        // make room to save registers.
        "addi sp, sp, -256",
        // save the registers.
        "sd ra, 0(sp)",
        "sd sp, 8(sp)",
        "sd gp, 16(sp)",
        "sd tp, 24(sp)",
        "sd t0, 32(sp)",
        "sd t1, 40(sp)",
        "sd t2, 48(sp)",
        "sd s0, 56(sp)",
        "sd s1, 64(sp)",
        "sd a0, 72(sp)",
        "sd a1, 80(sp)",
        "sd a2, 88(sp)",
        "sd a3, 96(sp)",
        "sd a4, 104(sp)",
        "sd a5, 112(sp)",
        "sd a6, 120(sp)",
        "sd a7, 128(sp)",
        "sd s2, 136(sp)",
        "sd s3, 144(sp)",
        "sd s4, 152(sp)",
        "sd s5, 160(sp)",
        "sd s6, 168(sp)",
        "sd s7, 176(sp)",
        "sd s8, 184(sp)",
        "sd s9, 192(sp)",
        "sd s10, 200(sp)",
        "sd s11, 208(sp)",
        "sd t3, 216(sp)",
        "sd t4, 224(sp)",
        "sd t5, 232(sp)",
        "sd t6, 240(sp)",
        // call the Rust trap handler in trap.rs
        "call {}",
        // restore registers.
        "ld ra, 0(sp)",
        "ld sp, 8(sp)",
        "ld gp, 16(sp)",
        // not this, in case we moved CPUs: ld tp, 24(sp)
        "ld t0, 32(sp)",
        "ld t1, 40(sp)",
        "ld t2, 48(sp)",
        "ld s0, 56(sp)",
        "ld s1, 64(sp)",
        "ld a0, 72(sp)",
        "ld a1, 80(sp)",
        "ld a2, 88(sp)",
        "ld a3, 96(sp)",
        "ld a4, 104(sp)",
        "ld a5, 112(sp)",
        "ld a6, 120(sp)",
        "ld a7, 128(sp)",
        "ld s2, 136(sp)",
        "ld s3, 144(sp)",
        "ld s4, 152(sp)",
        "ld s5, 160(sp)",
        "ld s6, 168(sp)",
        "ld s7, 176(sp)",
        "ld s8, 184(sp)",
        "ld s9, 192(sp)",
        "ld s10, 200(sp)",
        "ld s11, 208(sp)",
        "ld t3, 216(sp)",
        "ld t4, 224(sp)",
        "ld t5, 232(sp)",
        "ld t6, 240(sp)",
        "addi sp, sp, 256",
        // return to whatever we were doing in the kernel.
        "sret",
        sym kerneltrap
    )
}

fn kerneltrap() {
    // 读取陷阱原因
    let scause = r_scause();
    let sepc = r_sepc();
    let sstatus = r_sstatus();
    
    // 检查是否是中断（最高位为1）
    if (scause >> 63) & 1 != 0 {
        // 中断
        let interrupt_code = scause & 0xFFF;
        match interrupt_code {
            5 => {
                // 定时器中断
                TICKS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                // 发送一个字符表示收到定时器中断
                uartputc_sync(b'T');
                return;
            }
            9 => {
                // 外部中断（可能是 UART）
                uartputc_sync(b'E');
                return;
            }
            _ => {
                // 未知中断
                uartputc_sync(b'U');
                return;
            }
        }
    } else {
        // 异常
        match scause {
            0x9 => {
                // Environment call from S-mode (ecall)
                // 这可能是一个 SBI 调用，但我们没有 SBI 固件
                // 所以跳过这个指令并返回错误
                uartputc_sync(b'E');
                uartputc_sync(b'C');
                w_sepc(sepc + 4); // 跳过 ecall 指令
                // 设置返回值表示错误
                // 在 RISC-V 中，a0 是返回值寄存器
                // 但我们需要修改 trapframe 中的 a0
                // 暂时只返回
                return;
            }
            0xf => {
                // 存储页错误
                uartputc_sync(b'S');
                // 增加 sepc 跳过当前指令
                w_sepc(sepc + 4);
                return;
            }
            _ => {
                uartputc_sync(b'X');
            }
        }
    }
    
    // 如果到达这里，panic 并显示信息
    panic!(
        "kerneltrap: scause={:#x} sepc={:#x} sstatus={:#x}",
        scause, sepc, sstatus
    );
}

// set up to take exceptions and traps while in the kernel.
pub fn trapinithart() {
    w_stvec(kernelvec as *const () as usize);
}
