use crate::motor::MotorError;

pub trait Motor {
    fn power_on(&mut self) -> Result<(), MotorError>;
    fn power_off(&mut self) -> Result<(), MotorError>;
    fn set_velocity(&mut self, velocity: i16) -> Result<(), MotorError>;
    fn stop(&mut self,) -> Result<(), MotorError>;
    fn reset(&mut self) -> Result<(), MotorError>;
    fn process(&mut self);
}