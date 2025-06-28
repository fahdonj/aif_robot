use crate::dispatcher::Dispatcher;
use crate::deserialized_message::DeserializedMessage;
use crate::command::Command;

pub struct MessageDispatcher;

impl MessageDispatcher{
    pub fn new() -> Self {
        MessageDispatcher {}
    }
}

impl Dispatcher for MessageDispatcher {
    fn dispatch(&self, message: &str) {
        let mut parts = message.trim().split_whitespace();
        let _deserialized_message = DeserializedMessage {
            command: Command::from_str(parts.next().unwrap_or("")) ,
            arg1: parts.next().unwrap_or("0").parse().unwrap(),
            arg2: parts.next().unwrap_or("0").parse().unwrap(),    
            arg3: parts.next().unwrap_or("0").parse().unwrap(),
            arg4: parts.next().unwrap_or("0").parse().unwrap(),         
        };
    }
}