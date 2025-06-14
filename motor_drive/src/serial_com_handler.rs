use arduino_hal::{hal::port::{PD0, PD1}, pac::USART0, port::{mode::{Input, Output}, Pin}};

pub struct SerialComHandler
{
    buffer: [u8; 16],
    buffer_index: u8,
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
}