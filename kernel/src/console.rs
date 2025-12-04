use core::fmt::{self, Write};

use crate::syscall::sys_write;

struct Stdout;

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        sys_write(1, s.as_bytes());
        Ok(())
    }
}

pub fn print(args: fmt::Arguments) {
    Stdout.write_fmt(args).unwrap();
}

pub fn init() {
    //   initlock(&cons.lock, "cons");

    //   uartinit();

    //   // connect read and write system calls
    //   // to consoleread and consolewrite.
    //   devsw[CONSOLE].read = consoleread;
    //   devsw[CONSOLE].write = consolewrite;
}
