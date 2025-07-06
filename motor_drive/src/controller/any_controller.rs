use crate::{controller::{Controller, MultiMotorController}, dispatcher::DeserializedMessage, motor::Motor, serial::SerialPublisher};

pub enum AnyController<M1, M2, M3, M4>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{
    MultiMotorController(MultiMotorController<M1, M2, M3, M4>),
    // Add new controller here 
}

impl<M1, M2, M3, M4> Controller for AnyController<M1, M2, M3, M4>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{
    fn accept_and_handle(&mut self, deserialized_message: &DeserializedMessage) -> bool {
        match self {
            AnyController::MultiMotorController(ctrl) => ctrl.accept_and_handle(deserialized_message),
        }
    }   
    fn process<S: SerialPublisher>(&mut self, serial: &mut S) {
        match self {
            AnyController::MultiMotorController(ctrl) => ctrl.process(serial),
        }
    }
}