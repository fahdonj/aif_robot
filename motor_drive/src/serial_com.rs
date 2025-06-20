use arduino_hal::{hal::port::{PD0, PD1}, pac::USART0, port::{mode::{Input, Output}, Pin}};
use arduino_hal::prelude::*;

pub struct SerialCom
{
    buffer: [u8; 16],
    buffer_index: usize,
    serial_handle: arduino_hal::Usart<USART0,Pin<Input,PD0>,Pin<Output,PD1>>,
}

impl SerialCom {
    pub fn new(serial: arduino_hal::Usart<USART0,Pin<Input,PD0>,Pin<Output,PD1>>) -> Self {
        SerialCom {
            buffer: [0; 16], 
            buffer_index: 0,
            serial_handle: serial,
        }
    }

    pub fn process(&mut self) {

        let byte = nb::block!(self.serial_handle.read()).unwrap_infallible();
        
        if !byte.is_ascii(){
            return;
        }

        if byte == b'\r' {
            // REFACTOR : PARSING SHOULD BE DONE BY COMMAND
            self.parse_message();
            self.buffer_index = 0;

        
        } else if self.buffer_index < self.buffer.len() {
            self.buffer[self.buffer_index] = byte;
            self.buffer_index += 1;
        
        } else {
            self.buffer_index = 0;

        }
    }

    pub fn send_message(&mut self, message: &str) {
        ufmt::uwriteln!(self.serial_handle,"{}\r", message).unwrap_infallible();
    }

    // DO THIS IN COMMAND
    fn parse_message(&mut self) {
        let message =  {
            let raw_message = &self.buffer[..self.buffer_index];
            match core::str::from_utf8(raw_message){
                Ok(v) => v,
                Err(e) => panic!("Invalid UTF-8 sequence: {}", e)
            }
        };
        let message = message.trim();
        let mut tokens = message.split(' ');

        let command = tokens.next();

        match command {
            Some("v") => {
                let arg1 = tokens.next().unwrap_or("0");
                let arg2 = tokens.next().unwrap_or("0");

                let motor1_set_vel: i8 = arg1.parse().unwrap_or(0);
                let motor2_set_vel: i8 = arg2.parse().unwrap_or(0);

                ufmt::uwriteln!(self.serial_handle,"{} {} {}\r", "Received speed", motor1_set_vel, motor2_set_vel).unwrap_infallible();
            }
            _ => {
                self.send_message("None");
            }
        }           

    }
}