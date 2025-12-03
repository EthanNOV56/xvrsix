//
// formatted console output -- printf, panic.
//
use core::{str, sync::atomic::AtomicBool};

use crate::{SpinMutex, consputc};

pub const PANICKED: AtomicBool = AtomicBool::new(false);

// lock to avoid interleaving concurrent printf's.
// static mut PR: SpinMutex<bool> = SpinMutex::new(false, &"printf");

const DIGITS: &[u8] = b"0123456789abcdef";

fn print_int(xx: i32, base: i32, sign: bool) {
    let mut buf = [0u8; 16];
    let sign = sign && (xx < 0);
    let mut x = if sign { -xx } else { xx };

    let mut i = 0;
    loop {
        buf[i] = DIGITS[(x % base) as usize];
        i += 1;
        x /= base;
        if x == 0 {
            break;
        }
    }

    if sign {
        buf[i] = b'-';
        i += 1;
    }

    for _ in 0..i {
        consputc(buf[i]);
    }
}

fn print_ptr(mut x: u64) {
    consputc(b'0');
    consputc(b'x');
    for _ in 0..(8 * 2) {
        consputc(DIGITS[(x >> (8 * 8 - 4)) as usize]);
        x <<= 4;
    }
}

// Print to the console. only understands %d, %x, %p, %s.
// fn printf(fmt: )
// void
// printf(char *fmt, ...)
// {
//   va_list ap;
//   int i, c, locking;
//   char *s;

//   locking = pr.locking;
//   if(locking)
//     acquire(&pr.lock);

//   if (fmt == 0)
//     panic("null fmt");

//   va_start(ap, fmt);
//   for(i = 0; (c = fmt[i] & 0xff) != 0; i++){
//     if(c != '%'){
//       consputc(c);
//       continue;
//     }
//     c = fmt[++i] & 0xff;
//     if(c == 0)
//       break;
//     switch(c){
//     case 'd':
//       printint(va_arg(ap, int), 10, 1);
//       break;
//     case 'x':
//       printint(va_arg(ap, int), 16, 1);
//       break;
//     case 'p':
//       printptr(va_arg(ap, uint64));
//       break;
//     case 's':
//       if((s = va_arg(ap, char*)) == 0)
//         s = "(null)";
//       for(; *s; s++)
//         consputc(*s);
//       break;
//     case '%':
//       consputc('%');
//       break;
//     default:
//       // Print unknown % sequence to draw attention.
//       consputc('%');
//       consputc(c);
//       break;
//     }
//   }

//   if(locking)
//     release(&pr.lock);
// }

pub fn panic(s: &str) -> ! {
    // pr.locking = 0;
    // printf("panic: ");
    // printf(s);
    // printf("\n");
    PANICKED.store(true, core::sync::atomic::Ordering::SeqCst);
    loop {}
}

// void
// printfinit(void)
// {
//   initlock(&pr.lock, "pr");
//   pr.locking = 1;
// }
