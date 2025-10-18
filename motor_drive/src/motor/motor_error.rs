#[derive(Copy,Clone,PartialEq)]
pub enum MotorError {
    NoError,
    VelocityOutOfBounds,
}