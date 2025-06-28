use crate::controller::Controller;
use crate::mock_motor_controller::MockMotorController;
use crate::deserialized_message::DeserializedMessage;
use crate::serial_publisher::SerialPublisher;

pub enum AnyController {
    MockMotorController(MockMotorController),
    // Add new controller here 
}

impl Controller for AnyController {
    fn accept_and_handle(&self, deserialized_message: &DeserializedMessage) -> bool {
        match self {
            AnyController::MockMotorController(mock) => mock.accept_and_handle(deserialized_message),
        }
    }   
    fn process<S: SerialPublisher>(&self, serial: &mut S) {
        match self {
            AnyController::MockMotorController(mock) => mock.process(serial),
        }
    }
}