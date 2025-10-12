use crate::{controller::{Controller, MultiMotorController}, dispatcher::CommandMessage, motor::Motor};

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
    fn accept_and_handle(&mut self, command_message: &CommandMessage) -> bool {
        match self {
            AnyController::MultiMotorController(ctrl) => ctrl.accept_and_handle(command_message),
        }
    }   
    fn process(&mut self) {
        match self {
            AnyController::MultiMotorController(ctrl) => ctrl.process(),
        }
    }
}