#![no_std]
#![no_main]

use panic_halt as _;
mod serial_com;
use crate::serial_com::SerialCom;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let serial_handle = arduino_hal::default_serial!(dp, pins, 9600);

    let mut serial_com = SerialCom::new(serial_handle);

    serial_com.send_message("Hello World !");

    loop {
        serial_com.process();
    }
}