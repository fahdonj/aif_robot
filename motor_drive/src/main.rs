/*!
 * Serial communication concept.
 */
#![no_std]
#![no_main]

use arduino_hal::prelude::*;
use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    

    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let mut serial = arduino_hal::default_serial!(dp, pins, 9600);

    ufmt::uwriteln!(&mut serial, "Hello from Arduino!\r").unwrap_infallible();

    let mut buffer: [u8; 16] = [0; 16];
    let mut buffer_index = 0;

    loop {
        let byte = nb::block!(serial.read()).unwrap_infallible();
        if !byte.is_ascii(){
            continue;
        }

        if byte == b'\r' {
            let message = &buffer[..buffer_index];
            let message = match core::str::from_utf8(message){
                Ok(v) => v,
                Err(e) => panic!("Invalid UTF-8 sequence: {}", e)
            };
            buffer_index = 0;

            ufmt::uwriteln!(&mut serial,"{}\r",message).unwrap_infallible();

        } else if buffer_index < buffer.len() {
            buffer[buffer_index] = byte;
            buffer_index += 1;

        } else {
            buffer_index = 0;

        }
    }
}