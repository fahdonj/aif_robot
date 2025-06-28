use crate::{deserialized_message::DeserializedMessage, serial_publisher::SerialPublisher};

pub trait Controller {
    fn accept_and_handle(&self, deserialized_message: &DeserializedMessage) -> bool;
    fn process<S: SerialPublisher>(&self, serial: &mut S);        
}