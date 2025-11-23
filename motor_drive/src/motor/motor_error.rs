#[derive(Copy,Clone,PartialEq)]
pub enum MotorError {
    NoError = 0,
    NoModeSelected = 1,
    VelocityOutOfBounds = 2,
}