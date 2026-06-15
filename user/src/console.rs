use crate::write;
use crate::read;

const STDIN: usize = 0;
const STDOUT: usize = 1;

pub fn putchar(ch: u8) {
    write(STDOUT, &[ch]);
}

pub fn getchar() -> u8 {
    let mut c = [0u8; 1];
    read(STDIN, &mut c);
    c[0]
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ({
        $crate::console::print_fmt(format_args!($($arg)*));
    });
}

#[macro_export]
macro_rules! println {
    ($($arg:tt)*) => ({
        $crate::console::print_fmt(format_args!($($arg)*));
        $crate::console::putchar(b'\n');
    });
}

pub fn print_fmt(args: core::fmt::Arguments) {
    use core::fmt::Write;
    write!(Stdout, "{}", args).unwrap();
}

struct Stdout;

impl core::fmt::Write for Stdout {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for c in s.bytes() {
            putchar(c);
        }
        Ok(())
    }
}
