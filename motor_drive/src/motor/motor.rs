use crate::motor::{MotorFeedbackProvider, MotorMode};

pub trait Motor : MotorFeedbackProvider {
    fn power_on(&mut self);
    fn power_off(&mut self);
    fn is_powered(&self) -> bool;
    fn set_target_velocity(&mut self, velocity: i16);
    fn request_mode_change(&mut self, new_mode: MotorMode);
    fn stop(&mut self);
    fn reset_fault(&mut self);
    fn run(&mut self);
}