#![no_std] // don't link std library
#![no_main] // disable rust level entry point

mod vga_buffer;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {}
}

#[unsafe(no_mangle)] // ensure compiler outputs function as _start for bootloader
pub extern "C" fn _start() -> ! {
    // C calling convention, never returns
    println!("Hello World{}", "!");
    loop {}
}
