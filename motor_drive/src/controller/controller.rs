use crate::{dispatcher::DeserializedMessage, serial::SerialPublisher};

pub trait Controller {
    fn accept_and_handle(&mut self, deserialized_message: &DeserializedMessage) -> bool;
    fn process<S: SerialPublisher>(&mut self, serial: &mut S);        
}