//
// low-level driver routines for 16550a UART.
//
use crate::{
    drivers::println::{PANICKED, PANICKING},
    mm::memlo::UART0,
    sync::spinmutex::{SpinMutex, pop_off, push_off},
    task::proc::{sleep, wake_all},
};

use lazy_static::lazy_static;

use core::sync::atomic::{AtomicBool, AtomicUsize};

// the UART control registers are memory-mapped
// at address UART0. this macro returns the
// address of one of the registers.
pub const unsafe fn reg(reg: usize) -> *mut u8 {
    unsafe { (UART0 as *mut u8).add(reg) }
}

pub const fn read_reg(reg: usize) -> u8 {
    unsafe { *reg(reg) }
}

pub const fn write_reg(reg: usize, value: u8) {
    unsafe { *reg(reg) = value }
}

// the UART control registers.
// some have different meanings for read vs write.
// see http://byterunner.com/16550.html
const RHR: usize = 0; // receive holding register (for input bytes)
const THR: usize = 0; // transmit holding register (for output bytes)
const IER: usize = 1; // interrupt enable register
const IER_RX_ENABLE: u8 = 1 << 0;
const IER_TX_ENABLE: u8 = 1 << 1;
const FCR: usize = 2; // FIFO control register
const FCR_FIFO_ENABLE: u8 = 1 << 0;
const FCR_FIFO_CLEAR: u8 = 3 << 1; // clear the content of the two FIFOs
const ISR: usize = 2; // interrupt status register
const LCR: usize = 3; // line control register
const LCR_EIGHT_BITS: u8 = 3 << 0;
const LCR_BAUD_LATCH: u8 = 1 << 7; // special mode to set baud rate
const LSR: usize = 5; // line status register
const LSR_RX_READY: u8 = 1 << 0; // input is waiting to be read from RHR
const LSR_TX_IDLE: u8 = 1 << 5; // THR can accept another character to send

// for sending threads to synchronize with uart "ready" interrupts.
lazy_static! {
    static ref TX_LK: SpinMutex<()> = SpinMutex::new(());
    static ref UART_LK: SpinMutex<()> = SpinMutex::new(());
}
const TX_BZ: AtomicBool = AtomicBool::new(false); // is the UART busy sending?
const TX_CH: AtomicUsize = AtomicUsize::new(0); // &tx_chan is the "wait channel"

pub fn init() {
    // disable interrupts.
    write_reg(IER, 0x00);

    // special mode to set baud rate.
    write_reg(LCR, LCR_BAUD_LATCH);

    // LSB for baud rate of 38.4K.
    write_reg(0, 0x03);

    // MSB for baud rate of 38.4K.
    write_reg(1, 0x00);

    // leave set-baud mode,
    // and set word length to 8 bits, no parity.
    write_reg(LCR, LCR_EIGHT_BITS);

    // reset and enable FIFOs.
    write_reg(FCR, FCR_FIFO_ENABLE | FCR_FIFO_CLEAR);

    // enable transmit and receive interrupts.
    write_reg(IER, IER_TX_ENABLE | IER_RX_ENABLE);

    let _ = UART_LK.lock();
}

// transmit buf[] to the uart. it blocks if the
// uart is busy, so it cannot be called from
// interrupts, only from write() system calls.
fn uartwrite(buf: &[u8], n: usize) {
    let mut guard = TX_LK.lock();
    for i in 0..n {
        while TX_BZ.load(core::sync::atomic::Ordering::Acquire) {
            sleep(TX_CH, &mut guard, &TX_LK);
        }
        write_reg(THR, buf[i]);
        TX_BZ.store(false, core::sync::atomic::Ordering::Release);
    }
}

// write a byte to the uart without using
// interrupts, for use by kernel printf() and
// to echo characters. it spins waiting for the uart's
// output register to be empty.
// void
fn uartputc_sync(c: u8) {
    if !PANICKING.load(core::sync::atomic::Ordering::Acquire) {
        push_off();
    }

    if PANICKED.load(core::sync::atomic::Ordering::Acquire) {
        loop {} //TODO: Implement panic handling
    }
    // wait for UART to set Transmit Holding Empty in LSR.
    while (read_reg(LSR) & LSR_TX_IDLE) == 0 {
        core::hint::spin_loop();
    }
    write_reg(THR, c);

    if !PANICKING.load(core::sync::atomic::Ordering::Acquire) {
        pop_off();
    }
}

// try to read one input character from the UART.
// return -1 if none is waiting.
// int
fn uartgetc() -> Option<u8> {
    if (read_reg(LSR) & LSR_RX_READY) != 0 {
        Some(read_reg(RHR))
    } else {
        None
    }
}

// handle a uart interrupt, raised because input has
// arrived, or the uart is ready for more output, or
// both. called from devintr().
// void
fn uartintr() {
    read_reg(ISR); // acknowledge the interrupt
    let mut g = TX_LK.lock();
    if (read_reg(LSR) & LSR_RX_READY) != 0 {
        TX_BZ.store(false, core::sync::atomic::Ordering::Relaxed);
        wake_all(&mut TX_CH as *mut _ as _);
    }
    let _ = g;
    // read and process incoming characters, if any.
    while let Some(c) = uartgetc() {
        consoleintr(c);
    }
}
