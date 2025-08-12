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
    pub fn from_code(code: CommandCode) -> Self {
        match code {
            CODE_SET_MOTOR_VELOCITY => Command::SetMotorVelocity,
            CODE_ENABLE_MOTOR => Command::EnableMotor,
            CODE_RESET_MOTOR => Command::ResetMotor,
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