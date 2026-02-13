#![no_std]
#![no_main]

use core::panic::PanicInfo;

const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    print_string("Hello Jegan OS");

    loop {}
}

fn print_string(s: &str) {
    for (i, byte) in s.bytes().enumerate() {
        unsafe {
            *VGA_BUFFER.offset((i * 2) as isize) = byte;
            *VGA_BUFFER.offset((i * 2 + 1) as isize) = 0x0f;
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
