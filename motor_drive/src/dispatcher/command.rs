type CommandCode = [u8; 3];

const CODE_SET_MOTOR_VELOCITY: CommandCode = *b"VEL";
const CODE_ENABLE_MOTOR: CommandCode = *b"ENA";
const CODE_RESET_MOTOR: CommandCode = *b"RES";

#[derive(PartialEq)]
pub enum Command {
    Unknown,
    SetMotorVelocity,
    EnableMotor,
    ResetMotor,
    // Add new commands here 
}

impl Command {
    pub fn from_code(code: &[u8]) -> Self {
        match code {
            x if x == CODE_SET_MOTOR_VELOCITY.as_slice() => Command::SetMotorVelocity,
            x if x == CODE_ENABLE_MOTOR.as_slice() => Command::EnableMotor,
            x if x == CODE_RESET_MOTOR.as_slice() => Command::ResetMotor,
            _ => Command::Unknown,
        }
    }

    pub fn as_code(&self) -> CommandCode {
        match self {
            Command::SetMotorVelocity => CODE_SET_MOTOR_VELOCITY,
            Command::EnableMotor => CODE_ENABLE_MOTOR,
            Command::ResetMotor => CODE_RESET_MOTOR,
            Command::Unknown => *b"UNK",
        }
    }
}