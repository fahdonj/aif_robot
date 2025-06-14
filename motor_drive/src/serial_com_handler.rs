use arduino_hal::{hal::port::{PD0, PD1}, pac::USART0, port::{mode::{Input, Output}, Pin}};
use arduino_hal::prelude::*;

pub struct SerialComHandler
{
    buffer: [u8; 16],
    buffer_index: usize,
    serial: arduino_hal::Usart<USART0,Pin<Input,PD0>,Pin<Output,PD1>>,
}

impl SerialComHandler {
    pub fn new(serial: arduino_hal::Usart<USART0,Pin<Input,PD0>,Pin<Output,PD1>>) -> Self {
        SerialComHandler {
            buffer: [0; 16], 
            buffer_index: 0,
            serial,
        }
    }

    pub fn hello_world(&mut self) {
        ufmt::uwriteln!(self.serial, "Hello from Arduino!\r").unwrap_infallible();
    }

    pub fn process(&mut self) {

        let byte = nb::block!(self.serial.read()).unwrap_infallible();
        
        if !byte.is_ascii(){
            return;
        }

        if byte == b'\r' {
            let message =  &self.buffer[..self.buffer_index];
            let message = match core::str::from_utf8(message){
                Ok(v) => v,
                Err(e) => panic!("Invalid UTF-8 sequence: {}", e)
            };

            self.buffer_index = 0;
            ufmt::uwriteln!(self.serial,"{}\r",message).unwrap_infallible();
        
        } else if self.buffer_index < self.buffer.len() {
            self.buffer[self.buffer_index] = byte;
            self.buffer_index += 1;
        
        } else {
            self.buffer_index = 0;

        }
    }
}