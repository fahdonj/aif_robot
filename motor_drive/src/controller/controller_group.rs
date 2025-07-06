use crate::{controller::{AnyController, Controller}, dispatcher::{DeserializedMessage}, motor::Motor, serial::SerialPublisher};

pub struct ControllerGroup<M1, M2, M3, M4, const N: usize>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{
    controllers: [AnyController<M1, M2, M3, M4>; N],
}

impl<M1, M2, M3, M4, const N: usize> ControllerGroup<M1, M2, M3, M4, N>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{
    pub fn new(controllers: [AnyController<M1, M2, M3, M4>; N]) -> Self {
        ControllerGroup {
            controllers
        }
    }    
}    

impl<M1, M2, M3, M4, const N: usize> Controller for ControllerGroup<M1, M2, M3, M4, N>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{    
    fn accept_and_handle(&mut self, deserialized_message: &DeserializedMessage) -> bool {
        for ctrl in self.controllers.iter_mut() {
            if ctrl.accept_and_handle(deserialized_message) {
                return true
            }
        }
        false
    }

    fn process<S: SerialPublisher>(&mut self, serial: &mut S) {
        for ctrl in self.controllers.iter_mut() {
            ctrl.process(serial);
        }
    }
}