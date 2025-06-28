#![no_std]
#![no_main]

use panic_halt as _;
mod serial_communication;
mod dispatcher;
mod message_dispatcher;
mod deserialized_message;
mod command;
use crate::{serial_communication::SerialCommunication, message_dispatcher::MessageDispatcher};

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let serial_handle = arduino_hal::default_serial!(dp, pins, 9600);

    let message_dispatcher = MessageDispatcher::new();
    let mut serial_com = SerialCommunication::new(serial_handle, message_dispatcher);

    serial_com.publish("Hello from Arduino !");

    loop {
        serial_com.process();
    }
}