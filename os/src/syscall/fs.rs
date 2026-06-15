use crate::mm::{PageTable, VirtAddr};
use crate::task::{current_user_token, suspend_current_and_run_next};
use crate::sbi::console_getchar;

const FD_STDIN: usize = 0;
const FD_STDOUT: usize = 1;

pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    match fd {
        FD_STDOUT => {
            for i in 0..len {
                let va = buf as usize + i;
                let token = current_user_token();
                let page_table = PageTable::from_token(token);
                if let Some(pa) = page_table.translate_va(VirtAddr::from(va)) {
                    let ch = unsafe { *(pa.get_mut::<u8>()) };
                    crate::sbi::console_putchar(ch as usize);
                } else {
                    return -1;
                }
            }
            len as isize
        }
        _ => panic!("Unsupported fd in sys_write!"),
    }
}

pub fn sys_read(fd: usize, buf: *const u8, len: usize) -> isize {
    match fd {
        FD_STDIN => {
            if len == 0 {
                return 0;
            }
            let token = current_user_token();
            let page_table = PageTable::from_token(token);
            let mut i = 0;
            while i < len {
                let c = loop {
                    let ch = console_getchar();
                    // 没有输入时返回 usize::MAX (即 -1)
                    if ch != usize::MAX {
                        break ch;
                    }
                    suspend_current_and_run_next();
                };
                let ch = c as u8;
                let va = buf as usize + i;
                if let Some(pa) = page_table.translate_va(VirtAddr::from(va)) {
                    unsafe { *(pa.get_mut::<u8>()) = ch; }
                } else {
                    return -1;
                }
                i += 1;
                if ch == b'\n' || ch == b'\r' {
                    break;
                }
            }
            i as isize
        }
        _ => panic!("Unsupported fd in sys_read!"),
    }
}
