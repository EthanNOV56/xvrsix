use core::sync::atomic::AtomicBool;

pub const PANICKED: AtomicBool = AtomicBool::new(false);
pub const PANICKING: AtomicBool = AtomicBool::new(false);

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        $crate::console::print(format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };
    ($($arg:tt)*) => {{
        $crate::console::print(format_args!($($arg)*));
        $crate::console::print(format_args!("\n"));
    }};
}
