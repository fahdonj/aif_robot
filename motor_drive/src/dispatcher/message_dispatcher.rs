use crate::{controller::{ArrayOfControllers, Controller}, dispatcher::{Command, DeserializedMessage, Dispatcher}};


pub struct MessageDispatcher;
impl MessageDispatcher{
    pub fn new() -> Self {
        MessageDispatcher {}
    }
}

impl Dispatcher for MessageDispatcher {
    fn dispatch(&mut self, message: &str, controllers: &mut ArrayOfControllers) -> bool {
        let mut parts = message.trim().split_whitespace();
        let deserialized_message = DeserializedMessage {
            command: Command::from_str(parts.next().unwrap_or("")) ,
            arg1: parts.next().unwrap_or("0").parse().unwrap(),
            arg2: parts.next().unwrap_or("0").parse().unwrap(),    
            arg3: parts.next().unwrap_or("0").parse().unwrap(),
            arg4: parts.next().unwrap_or("0").parse().unwrap(),         
        };

        let mut handled = false;
        for ctrl in controllers.iter_mut() {
            if ctrl.accept_and_handle(&deserialized_message) {
                handled = true;
                break;
            }
        }
        handled
    }
}