use arduino_hal::{hal::port::{PD0, PD1}, pac::USART0, port::{mode::{Input, Output}, Pin}};
use arduino_hal::prelude::*;
use crate::command_dispatcher::CommandDispatcher;

pub struct SerialCom<D: CommandDispatcher>
{
    buffer: [u8; 16],
    buffer_index: usize,
    serial_handle: arduino_hal::Usart<USART0,Pin<Input,PD0>,Pin<Output,PD1>>,
    command_dispatcher: D,
}

impl <D: CommandDispatcher> SerialCom<D> {
    pub fn new(serial: arduino_hal::Usart<USART0,Pin<Input,PD0>,Pin<Output,PD1>>, command_dispatcher: D) -> Self {
        SerialCom {
            buffer: [0; 16], 
            buffer_index: 0,
            serial_handle: serial,
            command_dispatcher
        }
    }

    pub fn process(&mut self) {

        let byte = nb::block!(self.serial_handle.read()).unwrap_infallible();
        
        if !byte.is_ascii(){
            return;
        }

        if byte == b'\r' {
            // REFACTOR : PARSING SHOULD BE DONE BY COMMAND
            let message =  {
                let raw_message = &self.buffer[..self.buffer_index];
                match core::str::from_utf8(raw_message){
                    Ok(v) => v,
                    Err(e) => panic!("Invalid UTF-8 sequence: {}", e)
                }
            };
            self.command_dispatcher.dispatch(message);
            self.buffer_index = 0;
        
        } else if self.buffer_index < self.buffer.len() {
            self.buffer[self.buffer_index] = byte;
            self.buffer_index += 1;
        
        } else {
            self.buffer_index = 0;

        }
    }

    pub fn publish(&mut self, message: &str) {
        ufmt::uwriteln!(self.serial_handle,"{}\r", message).unwrap_infallible();
    }
}