use crate::{controller::Controller, dispatcher::{Command, CommandMessage, ResponseMessage}, publish_serial, read_serial_byte};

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

    pub fn process<C: Controller>(&mut self, controller: &mut C, byte: u8) {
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

            // let response = self.dispatch(message, controller);
            // publish_serial!(&response.serialize());

            publish_serial!(message.as_bytes());

            self.buffer_index = 0;
        
        } else if self.buffer_index < self.buffer.len() {
            self.buffer[self.buffer_index] = byte;
            self.buffer_index += 1;
        
        } else {
            self.buffer_index = 0;
        }
    }

    fn dispatch<C: Controller>(&self, message: &str, controller: &mut C) -> ResponseMessage {
        let mut parts = message.trim().split_whitespace();
        let command_message = CommandMessage {
            command: Command::from_code(parts.next().unwrap_or("UNK").as_bytes()) ,
            arg1: parts.next().unwrap_or("0").parse().unwrap(),
            arg2: parts.next().unwrap_or("0").parse().unwrap(),    
            arg3: parts.next().unwrap_or("0").parse().unwrap(),
            arg4: parts.next().unwrap_or("0").parse().unwrap(),         
        };

        let handled = controller.accept_and_handle(&command_message);

        ResponseMessage {command: command_message.command, success: handled}
    }
}