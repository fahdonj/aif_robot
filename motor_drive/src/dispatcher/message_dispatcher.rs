use crate::{controller::Controller, dispatcher::{Command, DeserializedMessage}, publish_serial, read_serial_byte};

pub struct MessageDispatcher
{
    buffer: [u8; 32],
    buffer_index: usize,
}

impl MessageDispatcher
{
    pub fn new() -> Self {
        MessageDispatcher {
            buffer: [0; 32], 
            buffer_index: 0,
        }
    }

    pub fn process_byte<C: Controller>(&mut self, controller: &mut C) {
        let byte = read_serial_byte!();
        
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

            let response = self.dispatch(message, controller);
            publish_serial!(response);

            self.buffer_index = 0;
        
        } else if self.buffer_index < self.buffer.len() {
            self.buffer[self.buffer_index] = byte;
            self.buffer_index += 1;
        
        } else {
            self.buffer_index = 0;
        }
    }

    fn dispatch<C: Controller>(&self, message: &str, controller: &mut C) -> &str {
        let mut parts = message.trim().split_whitespace();
        let deserialized_message = DeserializedMessage {
            command: Command::from_str(parts.next().unwrap_or("")) ,
            arg1: parts.next().unwrap_or("0").parse().unwrap(),
            arg2: parts.next().unwrap_or("0").parse().unwrap(),    
            arg3: parts.next().unwrap_or("0").parse().unwrap(),
            arg4: parts.next().unwrap_or("0").parse().unwrap(),         
        };

        let handled = controller.accept_and_handle(&deserialized_message);

        deserialized_message.command.response(handled)
    }
}