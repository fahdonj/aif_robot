use crate::motor::{MotorError, MotorMode, MotorState};

pub trait MotorFeedbackProvider {
    fn get_state(&self) -> MotorState;
    fn get_mode(&self) -> MotorMode;
    fn get_error(&self) -> MotorError;
    fn get_velocity(&self) -> i16;
}