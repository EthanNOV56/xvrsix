//
// low-level driver routines for 16550a UART.
//
use crate::{
    console::{consoleintr, println::PANICKED},
    mm::memlo::UART0,
    sync::spinmutex::{Mutex, SpinMutex, pop_off, push_off},
    task::pcb::{sleep, wake_all},
};

use alloc::sync::Arc;
use lazy_static::lazy_static;

use core::sync::atomic::{AtomicBool, AtomicUsize};

// the UART control registers are memory-mapped
// at address UART0. this macro returns the
// address of one of the registers.
fn read_reg(reg: usize) -> u8 {
    unsafe { core::ptr::read_volatile((UART0 + reg) as *const u8) }
}

fn write_reg(reg: usize, value: u8) {
    unsafe { core::ptr::write_volatile((UART0 + reg) as *mut u8, value) }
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
const UART_TX_BUF_SIZE: usize = 32;

// struct UartBuf {
//     pub buf: [u8; UART_TX_BUF_SIZE],
//     pub w: usize,
//     pub r: usize,
// }

// for sending threads to synchronize with uart "ready" interrupts.
lazy_static! {
    static ref UART_TX_LK: SpinMutex<()> = SpinMutex::new(());
    static ref UART_TX_BUF: SpinMutex<[u8; UART_TX_BUF_SIZE]> =
        SpinMutex::new([0; UART_TX_BUF_SIZE]);
    static ref UART_TX_W: AtomicUsize = AtomicUsize::new(0); // write next to uart_tx_buf[uart_tx_w % UART_TX_BUF_SIZE]
    static ref UART_TX_R: AtomicUsize = AtomicUsize::new(0); // read next from uart_tx_buf[uart_tx_r % UART_TX_BUF_SIZE]
}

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

    let _l = (*UART_TX_LK).lock();
}

// add a character to the output buffer and tell the
// UART to start sending if it isn't already.
// blocks if the output buffer is full.
// because it may block, it can't be called
// from interrupts; it's only suitable for use
// by write().
fn uartputc(c: u8) {
    let mut g = UART_TX_LK.lock();

    if PANICKED.load(core::sync::atomic::Ordering::Acquire) {
        panic!("PANICKED");
    }

    while UART_TX_W.load(core::sync::atomic::Ordering::Acquire)
        == UART_TX_R.load(core::sync::atomic::Ordering::Acquire) + UART_TX_BUF_SIZE
    {
        // buffer is full.
        // wait for uartstart() to open up space in the buffer.
        sleep(
            UART_TX_R.load(core::sync::atomic::Ordering::Acquire),
            &mut g,
            &(*UART_TX_LK),
        );
    }
    UART_TX_BUF.lock()[UART_TX_W.load(core::sync::atomic::Ordering::Acquire) % UART_TX_BUF_SIZE] =
        c;
    UART_TX_W.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    uartstart();
}

// write a byte to the uart without using
// interrupts, for use by kernel printf() and
// to echo characters. it spins waiting for the uart's
// output register to be empty.
pub fn uartputc_sync(c: u8) {
    push_off();

    if PANICKED.load(core::sync::atomic::Ordering::Acquire) {
        panic!("Panic occurred");
    }
    // wait for UART to set Transmit Holding Empty in LSR.
    while (read_reg(LSR) & LSR_TX_IDLE) == 0 {
        core::hint::spin_loop();
    }
    write_reg(THR, c);

    pop_off();
}

// if the UART is idle, and a character is waiting
// in the transmit buffer, send it.
// caller must hold uart_tx_lock.
// called from both the top- and bottom-half.
fn uartstart() {
    loop {
        if UART_TX_W.load(core::sync::atomic::Ordering::Acquire)
            == UART_TX_R.load(core::sync::atomic::Ordering::Acquire)
        {
            // transmit buffer is empty.
            read_reg(ISR);
            return;
        }

        if read_reg(LSR) & LSR_TX_IDLE == 0 {
            // the UART transmit holding register is full,
            // so we cannot give it another byte.
            // it will interrupt when it's ready for a new byte.
            return;
        }

        let c = UART_TX_BUF.lock()
            [UART_TX_R.load(core::sync::atomic::Ordering::Acquire) % UART_TX_BUF_SIZE];
        UART_TX_R.fetch_add(1, core::sync::atomic::Ordering::Relaxed);

        // maybe uartputc() is waiting for space in the buffer.
        wake_all(UART_TX_R.load(core::sync::atomic::Ordering::Acquire));

        write_reg(THR, c);
    }
}

// try to read one input character from the UART.
pub fn uartgetc() -> Option<u8> {
    if (read_reg(LSR) & LSR_RX_READY) != 0 {
        Some(read_reg(RHR))
    } else {
        None
    }
}

// handle a uart interrupt, raised because input has
// arrived, or the uart is ready for more output, or
// both. called from devintr().
pub fn uartintr() {
    // read and process incoming characters.
    loop {
        while let Some(c) = uartgetc() {
            consoleintr(c);
        }

        // send buffered characters.
        let g = UART_TX_LK.lock();
        uartstart();
    }
}

pub fn print(s: &str) {
    for c in s.bytes() {
        uartputc(c);
    }
}

pub fn println(s: &str) {
    print(s);
    uartputc(b'\n');
}
