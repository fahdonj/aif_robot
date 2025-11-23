#[derive(Copy,Clone,PartialEq)]
pub enum MotorMode {
    NoMode = 0,
    VelocityControl = 1,
    PositionControl = 2, // not implemented for now
    TorqueControl = 3,   // not implemented for now
}

impl MotorMode {
    pub fn from_u8(value: u8)->Option<Self> {
        match value {
            0 => Some(MotorMode::NoMode),
            1 => Some(MotorMode::VelocityControl),
            2 => Some(MotorMode::PositionControl),
            3 => Some(MotorMode::TorqueControl),
            _ => None
        }
    }
}