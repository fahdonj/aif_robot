use crate::{controller::Controller, dispatcher::{Command, DeserializedMessage}, serial::SerialPublisher};


pub struct MultiMotorController;

impl MultiMotorController {
    pub fn new() -> Self {
        MultiMotorController{}
    }
}

impl Controller for MultiMotorController {
    fn accept_and_handle(&mut self, deserialized_message: &DeserializedMessage) -> bool {   
        deserialized_message.command == Command::SetMotorVelocity
    }

    fn process<S: SerialPublisher>(&self, _serial: &mut S) {
        ;
    }
}