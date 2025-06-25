use crate::dispatcher::Dispatcher;

pub struct MessageDispatcher;

impl MessageDispatcher{
    pub fn new() -> Self {
        MessageDispatcher {}
    }
}

impl Dispatcher for MessageDispatcher {
    fn dispatch(&self, message: &str) {
        let cleaned = message.trim();
        let mut parts = cleaned.split(' ');

        // NEED TO CONTINUE CODE HERE
        let _command = parts.next().unwrap_or("0");
        let _arg1 = parts.next().unwrap_or("0").parse().unwrap_or(0);
        let _arg2 = parts.next().unwrap_or("0").parse().unwrap_or(0);
    }
}