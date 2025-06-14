#![no_std]
#![no_main]

use panic_halt as _;
mod serial_com_handler;
use crate::serial_com_handler::SerialComHandler;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let serial = arduino_hal::default_serial!(dp, pins, 9600);

    let mut serial_com_handler = SerialComHandler::new(serial);

    serial_com_handler.hello_world();

    loop {
        serial_com_handler.process();
    }
}