#![no_std]
#![no_main]

use panic_halt as _;
mod serial_com;
mod serial_command_dispatcher;
mod command;
mod command_dispatcher;
use crate::{serial_com::SerialCom, serial_command_dispatcher::SerialCommandDispatcher};

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let serial_handle = arduino_hal::default_serial!(dp, pins, 9600);

    let command_dispatcher = SerialCommandDispatcher::new();
    let mut serial_com = SerialCom::new(serial_handle, command_dispatcher);

    serial_com.publish("Hello World !");

    loop {
        serial_com.process();
    }
}