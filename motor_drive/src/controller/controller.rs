use crate::{dispatcher::CommandMessage};

pub trait Controller {
    fn accept_and_handle(&mut self, command_message_message: &CommandMessage) -> bool;
    fn process(&mut self);      
}