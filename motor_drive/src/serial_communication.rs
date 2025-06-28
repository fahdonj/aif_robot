use arduino_hal::{hal::port::{PD0, PD1}, pac::USART0, port::{mode::{Input, Output}, Pin}};
use arduino_hal::prelude::*;
use crate::{array_of_controllers::ArrayOfControllers, dispatcher::Dispatcher, serial_publisher::SerialPublisher};

pub struct SerialCommunication<D: Dispatcher>
{
    buffer: [u8; 32],
    buffer_index: usize,
    serial_handle: arduino_hal::Usart<USART0,Pin<Input,PD0>,Pin<Output,PD1>>,
    dispatcher: D,
}

impl <D: Dispatcher> SerialCommunication<D> {
    pub fn new(serial_handle: arduino_hal::Usart<USART0,Pin<Input,PD0>,Pin<Output,PD1>>, dispatcher: D) -> Self {
        SerialCommunication {
            buffer: [0; 32], 
            buffer_index: 0,
            serial_handle,
            dispatcher
        }
    }

    pub fn process(&mut self, controllers: &mut ArrayOfControllers) {

        let byte = nb::block!(self.serial_handle.read()).unwrap_infallible();
        
        if !byte.is_ascii(){
            return;
        }

        if byte == b'\r' {
            let message =  {
                let raw_message = &self.buffer[..self.buffer_index];
                match core::str::from_utf8(raw_message){
                    Ok(v) => v,
                    Err(e) => panic!("Invalid UTF-8 sequence: {}", e)
                }
            };

            let handled = self.dispatcher.dispatch(message, controllers);
            
            self.publish(
                if handled {
                    "YESSS I FOUND A CONTROLLER FOR MY MESSAGE"
                } else {
                    "OHH NOOO ! No controller for me"
                }
            );

            self.buffer_index = 0;
        
        } else if self.buffer_index < self.buffer.len() {
            self.buffer[self.buffer_index] = byte;
            self.buffer_index += 1;
        
        } else {
            self.buffer_index = 0;

        }
    }
}

impl <D: Dispatcher> SerialPublisher for SerialCommunication<D> {
    fn publish(&mut self, message: &str) {
        ufmt::uwriteln!(self.serial_handle,"{}\r", message).unwrap_infallible();
    }
}