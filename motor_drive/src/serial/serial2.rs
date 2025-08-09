use arduino_hal::{hal::port::{PD0, PD1}, pac::USART0, port::{mode::{Input, Output}, Pin}, Usart};

pub static mut SERIAL_PORT: Option<Usart<USART0,Pin<Input,PD0>,Pin<Output,PD1>>> = None;

pub fn set_port(port: Usart<USART0,Pin<Input,PD0>,Pin<Output,PD1>>) {
    unsafe {
        SERIAL_PORT = Some(port);
    }
}

#[macro_export]
macro_rules! publish_serial {
    ($message:expr) => {
        let message_str: &str = $message;

        unsafe {
            use crate::serial::SERIAL_PORT;
            use arduino_hal::prelude::*;

            if let Some(port) = SERIAL_PORT.as_mut() {
                ufmt::uwriteln!(port,"{}\r", message_str).unwrap_infallible();
            }
        }
    };
}