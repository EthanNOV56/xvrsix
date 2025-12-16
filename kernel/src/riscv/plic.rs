use crate::{
    mm::memlo::{PLIC, PLIC_SENABLE, PLIC_SPRIORITY, UART0_IRQ, VIRTIO0_IRQ},
    task::cpu::cpu_id,
};

use core::ptr::write_volatile;

pub fn plicinit() {
    // set desired IRQ priorities non-zero (otherwise disabled).
    unsafe {
        write_volatile((PLIC + UART0_IRQ * 4) as *mut u32, 1);
        write_volatile((PLIC + VIRTIO0_IRQ * 4) as *mut u32, 1);
    }
}

pub fn plicinithart() {
    let hart = cpu_id();

    // set enable bits for this hart's S-mode
    // for the uart and virtio disk.
    unsafe {
        write_volatile(
            (PLIC_SENABLE(hart)) as *mut u32,
            (1 << UART0_IRQ) | (1 << VIRTIO0_IRQ),
        );
    }

    // set this hart's S-mode priority threshold to 0.
    unsafe {
        write_volatile((PLIC_SPRIORITY(hart)) as *mut u32, 0);
    }
}
