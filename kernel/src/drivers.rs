use crate::{
    fs::file::{CONSOLE, DEVSW},
    sync::spinmutex::SpinMutex,
};

pub mod uart;
#[macro_use]
pub mod println;

const INPUT_BUF: usize = 128;

struct Console {
    pub buf: [u8; INPUT_BUF],
    pub r: usize, // Read index
    pub w: usize, // Write index
    pub e: usize, // Edit index
}

impl Console {
    pub const fn new() -> Self {
        Console {
            buf: [0; INPUT_BUF],
            r: 0,
            w: 0,
            e: 0,
        }
    }
}

static mut CONS: SpinMutex<Console> = SpinMutex::new(Console::new());

fn read(user_dst: usize, dst: usize, len: usize) -> usize {
    let mut target = len as i32;
    // let mut c;
    // let mut cbuf;
    // let mut guard = unsafe { CONS.lock() };
    while target > 0 {}
    // while(n > 0){
    //   // wait until interrupt handler has put some
    //   // input into cons.buffer.
    //   while(cons.r == cons.w){
    //     if(myproc()->killed){
    //       release(&cons.lock);
    //       return -1;
    //     }
    //     sleep(&cons.r, &cons.lock);
    //   }

    //   c = cons.buf[cons.r++ % INPUT_BUF];

    //   if(c == C('D')){  // end-of-file
    //     if(n < target){
    //       // Save ^D for next time, to make sure
    //       // caller gets a 0-byte result.
    //       cons.r--;
    //     }
    //     break;
    //   }

    //   // copy the input byte to the user-space buffer.
    //   cbuf = c;
    //   if(either_copyout(user_dst, dst, &cbuf, 1) == -1)
    //     break;

    //   dst++;
    //   --n;

    //   if(c == '\n'){
    //     // a whole line has arrived, return to
    //     // the user-level read().
    //     break;
    //   }
    // }
    // release(&cons.lock);

    // return target - n;
    target as usize - len
}

fn write(user_src: usize, src: usize, len: usize) -> usize {
    114514
}

pub fn init() {
    uart::init();

    // connect read and write system calls
    // to consoleread and consolewrite.
    unsafe {
        DEVSW[CONSOLE].read = read;
        DEVSW[CONSOLE].write = write;
    }
}

pub fn print(args: core::fmt::Arguments) {}
