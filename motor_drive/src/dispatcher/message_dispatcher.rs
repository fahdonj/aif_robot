use crate::{controller::Controller, dispatcher::{Command, DeserializedMessage, Dispatcher}};

pub struct MessageDispatcher;
impl MessageDispatcher
{
    pub fn new() -> Self {
        MessageDispatcher {}
    }
}

impl Dispatcher for MessageDispatcher
{
    fn dispatch<C: Controller>(&mut self, message: &str, controller: &mut C) -> bool {
        let mut parts = message.trim().split_whitespace();
        let deserialized_message = DeserializedMessage {
            command: Command::from_str(parts.next().unwrap_or("")) ,
            arg1: parts.next().unwrap_or("0").parse().unwrap(),
            arg2: parts.next().unwrap_or("0").parse().unwrap(),    
            arg3: parts.next().unwrap_or("0").parse().unwrap(),
            arg4: parts.next().unwrap_or("0").parse().unwrap(),         
        };

        controller.accept_and_handle(&deserialized_message)
    }
}