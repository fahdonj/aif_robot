#[derive(PartialEq)]
pub enum Command {
    NoCommand,
    SetMotorVelocity,
    // Add new commands here 
}

impl Command {
    pub fn from_str(s: &str) -> Self {
        match s {
            "v" => Command::SetMotorVelocity,
            _ => Command::NoCommand,
        }
    }
}