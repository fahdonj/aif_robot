#[derive(PartialEq)]
pub enum Command {
    NoCommand,
    SetMotorVelocity,
    EnableMotor,
    ResetMotor,
    // Add new commands here 
}

impl Command {
    pub fn from_str(s: &str) -> Self {
        match s {
            "v" => Command::SetMotorVelocity,
            "en" => Command::EnableMotor,
            "re" => Command::ResetMotor,
            _ => Command::NoCommand,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Command::SetMotorVelocity => "v",
            Command::EnableMotor => "en",
            Command::ResetMotor => "re",
            Command::NoCommand => "",
        }
    }

    pub fn response(&self, handled: bool) -> &'static str {
        match (self, handled) {
            (Command::EnableMotor, true) => "en 1",
            (Command::EnableMotor, false) => "en 0",
            (Command::SetMotorVelocity, true) => "v 1",
            (Command::SetMotorVelocity, false) => "v 0",
            (Command::ResetMotor, true) => "re 1",
            (Command::ResetMotor, false) => "re 0",
            _ => "unknown 0",
        }
    }
}