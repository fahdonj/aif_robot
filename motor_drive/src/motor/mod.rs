pub mod motor;
pub mod dc_motor;
pub mod motor_state;
pub mod motor_error;

pub use motor::Motor;
pub use dc_motor::DcMotor;
pub use motor_state::MotorState;
pub use motor_error::MotorError;