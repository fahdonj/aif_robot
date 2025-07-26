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
}