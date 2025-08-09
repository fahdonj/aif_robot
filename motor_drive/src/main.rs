#![no_std]
#![no_main]

use panic_halt as _;

mod common;
mod dispatcher;
mod controller;
mod motor;
mod serial;

#[arduino_hal::entry]
fn main() -> ! {

    // IO
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    // Serial
    serial::set_port(arduino_hal::default_serial!(dp, pins, 9600));

    publish_serial!("hello world");

    loop {
        publish_serial!("hello again");
    }
}