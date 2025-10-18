#![no_std]
#![no_main]

use panic_halt as _;

mod motor;
mod com_handler;
mod serial;

#[arduino_hal::entry]
fn main() -> ! {
    loop {}
}