#![no_std]
#![no_main]

mod bios;
mod interrupt_handler;
mod mmio;
mod runtime;

use core::panic::PanicInfo;

use bios::wait_for_vblank;
use mmio::{display, interrupt, display::{DISPSTAT, DISPCNT}, interrupt::{IE, IME}};

use crate::mmio::background::BG_PALETTE4;

#[unsafe(no_mangle)]
fn main() -> ! {
    // Enable interrupts.
    unsafe {
        DISPSTAT.write_volatile(display::Status::new().with_vblank_irq(true));
        IE.write_volatile(interrupt::Flags::new().with_vblank(true));
        IME.write_volatile(true);
    }

    // Enable background.
    unsafe {
        DISPCNT.write_volatile(
            display::Control::new()
                .with_bg_mode(0)
                .with_bg0(true),
        );
    }

    // Write a color to the background.
    unsafe {
        // Write a teal color as the first palette value.
        //
        // This will cause it to be used as the full background color.
        BG_PALETTE4.cast::<u16>().write_volatile(0x6385);
    }

    loop {
        wait_for_vblank();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        wait_for_vblank();
    }
}
