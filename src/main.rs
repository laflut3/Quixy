#![no_std]
#![no_main]

use core::panic::PanicInfo;

// SAFETY: this kernel binary has one entry point and must export its stable linker name.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
  loop {
    core::hint::spin_loop();
  }
}

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
  loop {
    core::hint::spin_loop();
  }
}
