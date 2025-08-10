use crate::{dispatcher::DeserializedMessage};

pub trait Controller {
    fn accept_and_handle(&mut self, deserialized_message: &DeserializedMessage) -> bool;
    fn process(&mut self);        
}