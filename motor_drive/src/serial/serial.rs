use arduino_hal::{hal::port::{PE0, PE1}, pac::USART0, port::{mode::{Input, Output}, Pin}, Usart};

pub static mut SERIAL_PORT: Option<Usart<USART0,Pin<Input,PE0>,Pin<Output,PE1>>> = None;

#[macro_export]
macro_rules! set_port {
    ($port:expr) => {
        unsafe {
            use crate::serial::SERIAL_PORT;
            SERIAL_PORT = Some($port);
        }        
    };
}

#[macro_export]
macro_rules! publish_serial {
    ($message:expr) => {
        let message_buf: &[u8] = $message;
        let message_str = core::str::from_utf8(message_buf).unwrap();

        unsafe {
            use crate::serial::SERIAL_PORT;
            use arduino_hal::prelude::*;

            if let Some(port) = SERIAL_PORT.as_mut() {
                ufmt::uwriteln!(port,"{}\r", message_str).unwrap_infallible();
            }
        }
    };
}

#[macro_export]
macro_rules! send_serial_bytes {
    ($bytes:expr) => {
        let data: &[u8] = $bytes;

        unsafe {
            use crate::serial::SERIAL_PORT;
            use arduino_hal::prelude::*;

            if let Some(port) = SERIAL_PORT.as_mut() {
                for &byte in data {
                    nb::block!(port.write(byte)).unwrap_infallible();
                }
            }               
        }
    };
}

#[macro_export]
macro_rules! read_serial_byte {
    () => {

        unsafe {
            use arduino_hal::prelude::*;
            use crate::serial::SERIAL_PORT;
            use nb::Error as NbError;            
            
            if let Some(port) = SERIAL_PORT.as_mut() {
                match port.read() {
                    Ok(byte) => Some(byte),
                    Err(NbError::WouldBlock) => None, // no new data yet
                    Err(NbError::Other(_)) => None,   // ignore other errors for now
                }
            } else {
                None // serial port not initialized
            }
        }
    };
}