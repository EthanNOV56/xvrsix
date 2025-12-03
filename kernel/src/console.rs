const BACKSPACE: u8 = 0x100;

// Control-x
const fn ctrl(c: u8) -> u8 {
    c - b'@'
}

// send one character to the uart.
// called by printf, and to echo input characters,
// but not from write().
//
pub fn consputc(c: u8) {
    match c {
        BACKSPACE => {
            // if the user typed backspace, overwrite with a space.
            uartputc_sync(b'\b'); uartputc_sync(b' '); uartputc_sync(b'\b');
        }
        _ => {
            uartputc_sync(c);
        }
    }
}
