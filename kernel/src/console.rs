use core::fmt::{self, Write};

//
// Console input and output, to the uart.
// Reads are line at a time.
// Implements special input characters:
//   newline -- end of line
//   control-h -- backspace
//   control-u -- kill line
//   control-d -- end of file
//   control-p -- print process list
//
use crate::{
    console::uart::uartputc_sync,
    sync::spinmutex::SpinMutex,
    task::proc::{procdump, wake_all},
};

use lazy_static::lazy_static;

pub mod uart;
#[macro_use]
pub mod println;

struct Stdout;

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            consputc(c as usize);
        }
        Ok(())
    }
}

pub fn kprint(args: fmt::Arguments) {
    Stdout.write_fmt(args).unwrap();
}

const BACKSPACE: usize = 0x100; // erase the last output character
// Control-x
#[allow(non_snake_case)]
const fn C(x: u8) -> u8 {
    x - b'@'
}

//
// send one character to the uart, but don't use
// interrupts or sleep(). safe to be called from
// interrupts, e.g. by printf and to echo input
// characters.
//
fn consputc(c: usize) {
    match c {
        BACKSPACE => {
            // if the user typed backspace, overwrite with a space.
            uartputc_sync(b'\x08');
            uartputc_sync(b' ');
            uartputc_sync(b'\x08');
        }
        _ => {
            uartputc_sync(c as _);
        }
    }
}

// input
const INPUT_BUF_SIZE: usize = 128;
#[repr(C)]
struct Cons {
    buf: [u8; INPUT_BUF_SIZE],
    r: u8, // Read index
    w: u8, // Write index
    e: u8, // Edit index
}

lazy_static! {
    static ref CONS: SpinMutex<Cons> = SpinMutex::new(Cons {
        buf: [0; INPUT_BUF_SIZE],
        r: 0,
        w: 0,
        e: 0,
    });
}

//
// user write() system calls to the console go here.
// uses sleep() and UART interrupts.
//
// int
fn consolewrite(user_src: bool, src: usize, n: usize) -> i32 {
    //   char buf[32]; // move batches from user space to uart.
    //   int i = 0;

    //   while(i < n){
    //     int nn = sizeof(buf);
    //     if(nn > n - i)
    //       nn = n - i;
    //     if(either_copyin(buf, user_src, src+i, nn) == -1)
    //       break;
    //     uartwrite(buf, nn);
    //     i += nn;
    //   }

    //   return i;
    114514
}

// //
// // user read()s from the console go here.
// // copy (up to) a whole input line to dst.
// // user_dst indicates whether dst is a user
// // or kernel address.
// //
// int
// consoleread(int user_dst, uint64 dst, int n)
// {
//   uint target;
//   int c;
//   char cbuf;

//   target = n;
//   acquire(&cons.lock);
//   while(n > 0){
//     // wait until interrupt handler has put some
//     // input into cons.buffer.
//     while(cons.r == cons.w){
//       if(killed(myproc())){
//         release(&cons.lock);
//         return -1;
//       }
//       sleep(&cons.r, &cons.lock);
//     }

//     c = cons.buf[cons.r++ % INPUT_BUF_SIZE];

//     if(c == C('D')){  // end-of-file
//       if(n < target){
//         // Save ^D for next time, to make sure
//         // caller gets a 0-byte result.
//         cons.r--;
//       }
//       break;
//     }

//     // copy the input byte to the user-space buffer.
//     cbuf = c;
//     if(either_copyout(user_dst, dst, &cbuf, 1) == -1)
//       break;

//     dst++;
//     --n;

//     if(c == '\n'){
//       // a whole line has arrived, return to
//       // the user-level read().
//       break;
//     }
//   }
//   release(&cons.lock);

//   return target - n;
// }

//
// the console input interrupt handler.
// uartintr() calls this for input character.
// do erase/kill processing, append to cons.buf,
// wake up consoleread() if a whole line has arrived.
//
pub fn consoleintr(c: u8) {
    let mut cons = CONS.lock();
    if c == C(b'P')
    // Print process list.
    {
        procdump();
    } else if c == C(b'U')
    // Kill line.
    {
        while cons.e != cons.w && cons.buf[(cons.e as usize - 1) % INPUT_BUF_SIZE] != b'\n' {
            cons.e -= 1;
            consputc(BACKSPACE);
        }
    } else if c == C(b'H') // Backspace
        || c == b'\x7f'
    // Delete key
    {
        if cons.e != cons.w {
            cons.e -= 1;
            consputc(BACKSPACE);
        }
    } else {
        if c != 0 && ((cons.e - cons.r) as usize) < INPUT_BUF_SIZE {
            if c == b'\r' {
                let c = b'\n';
            }

            // echo back to the user.
            consputc(c as _);

            // store for consumption by consoleread().
            let cursor = cons.e as usize % INPUT_BUF_SIZE;
            cons.buf[cursor] = c;
            cons.e += 1;

            if c == b'\n' || c == C(b'D') || ((cons.e - cons.r) as usize) == INPUT_BUF_SIZE {
                // wake up consoleread() if a whole line (or end-of-file) has arrived.
                cons.w = cons.e;
                wake_all(cons.r as _);
            }
        }
    }
}

// void
pub fn init() {
    let _l = (*CONS).lock();

    uart::init();

    // connect read and write system calls
    // to consoleread and consolewrite.
    //   devsw[CONSOLE].read = consoleread;
    //   devsw[CONSOLE].write = consolewrite;
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        $crate::console::kprint(format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };
    ($($arg:tt)*) => {{
        $crate::console::kprint(format_args!($($arg)*));
        $crate::console::kprint(format_args!("\n"));
    }};
}
