use core::{
    fmt::{self, Write},
    sync::atomic::AtomicBool,
};

use lazy_static::lazy_static;

use crate::{
    console::consputc,
    sync::spinmutex::{Mutex, SpinMutex},
};

pub const PANICKED: AtomicBool = AtomicBool::new(false);

static DIGITS: [u8; 16] = [
    b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b'a', b'b', b'c', b'd', b'e', b'f',
];

lazy_static! {
    static ref PR: SpinMutex<()> = SpinMutex::new(());
}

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
    let l = PR.lock();
    Stdout.write_fmt(args).unwrap();
}

// static void
fn printint(xx: i32, base: u8, sign: bool) {
    let mut buf = [0; 16];
    let base = base as i32;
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
        consputc(buf[i] as _);
    }
}

// static void
// printptr(uint64 x)
// {
//   int i;
//   consputc('0');
//   consputc('x');
//   for (i = 0; i < (sizeof(uint64) * 2); i++, x <<= 4)
//     consputc(digits[x >> (sizeof(uint64) * 8 - 4)]);
// }

// Print to the console.
// int
// printf(char *fmt, ...)
// {
//   va_list ap;
//   int i, cx, c0, c1, c2, locking;
//   char *s;

//   locking = pr.locking;
//   if(locking)
//     acquire(&pr.lock);

//   va_start(ap, fmt);
//   for(i = 0; (cx = fmt[i] & 0xff) != 0; i++){
//     if(cx != '%'){
//       consputc(cx);
//       continue;
//     }
//     i++;
//     c0 = fmt[i+0] & 0xff;
//     c1 = c2 = 0;
//     if(c0) c1 = fmt[i+1] & 0xff;
//     if(c1) c2 = fmt[i+2] & 0xff;
//     if(c0 == 'd'){
//       printint(va_arg(ap, int), 10, 1);
//     } else if(c0 == 'l' && c1 == 'd'){
//       printint(va_arg(ap, uint64), 10, 1);
//       i += 1;
//     } else if(c0 == 'l' && c1 == 'l' && c2 == 'd'){
//       printint(va_arg(ap, uint64), 10, 1);
//       i += 2;
//     } else if(c0 == 'u'){
//       printint(va_arg(ap, int), 10, 0);
//     } else if(c0 == 'l' && c1 == 'u'){
//       printint(va_arg(ap, uint64), 10, 0);
//       i += 1;
//     } else if(c0 == 'l' && c1 == 'l' && c2 == 'u'){
//       printint(va_arg(ap, uint64), 10, 0);
//       i += 2;
//     } else if(c0 == 'x'){
//       printint(va_arg(ap, int), 16, 0);
//     } else if(c0 == 'l' && c1 == 'x'){
//       printint(va_arg(ap, uint64), 16, 0);
//       i += 1;
//     } else if(c0 == 'l' && c1 == 'l' && c2 == 'x'){
//       printint(va_arg(ap, uint64), 16, 0);
//       i += 2;
//     } else if(c0 == 'p'){
//       printptr(va_arg(ap, uint64));
//     } else if(c0 == 's'){
//       if((s = va_arg(ap, char*)) == 0)
//         s = "(null)";
//       for(; *s; s++)
//         consputc(*s);
//     } else if(c0 == '%'){
//       consputc('%');
//     } else if(c0 == 0){
//       break;
//     } else {
//       // Print unknown % sequence to draw attention.
//       consputc('%');
//       consputc(c0);
//     }

// #if 0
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
// #endif
//   }
//   va_end(ap);

//   if(locking)
//     release(&pr.lock);

//   return 0;
// }

// void
// panic(char *s)
// {
//   pr.locking = 0;
//   printf("panic: ");
//   printf("%s\n", s);
//   panicked = 1; // freeze uart output from other CPUs
//   for(;;)
//     ;
// }

// void
// printfinit(void)
// {
//   initlock(&pr.lock, "pr");
//   pr.locking = 1;
// }
