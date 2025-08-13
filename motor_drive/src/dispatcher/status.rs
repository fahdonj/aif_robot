type StatusCode = [u8; 3];

const CODE_MOTOR_STATE: StatusCode = *b"SOM";
const CODE_MOTOR_VELOCITY: StatusCode = *b"VEL";
const CODE_MOTOR_POSITION: StatusCode = *b"POS";

#[derive(PartialEq)]
pub enum Status {
    Unknown,
    MotorState,
    MotorVelocity,
    MotorPosition,
    // Add new status here 
}

impl Status {
    pub fn from_code(code: StatusCode) -> Self {
        match code {
            CODE_MOTOR_STATE => Status::MotorState,
            CODE_MOTOR_VELOCITY => Status::MotorVelocity,
            CODE_MOTOR_POSITION => Status::MotorPosition,
            _ => Status::Unknown,
        }
    }

    pub fn as_code(&self) -> StatusCode {
        match self {
            Status::MotorState => CODE_MOTOR_STATE,
            Status::MotorVelocity => CODE_MOTOR_VELOCITY,
            Status::MotorPosition => CODE_MOTOR_POSITION,
            Status::Unknown => *b"UNK",
        }
    }
}