use crate::{controller::Controller, dispatcher::{Command, DeserializedMessage}, serial::SerialPublisher};

pub struct MockMotorController {
    name: &'static str,
}

impl MockMotorController {
    pub fn new(name: &'static str) -> Self {
        MockMotorController{
            name
        }
    }
}

impl Controller for MockMotorController {

    fn accept_and_handle(&mut self, deserialized_message: &DeserializedMessage) -> bool {   
        deserialized_message.command == Command::SetMotorVelocity
    }
    fn process<S: SerialPublisher>(&self, serial: &mut S) {
        serial.publish("Hello from ");
        serial.publish(self.name);
    }
}