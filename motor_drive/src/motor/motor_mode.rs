#[derive(Copy,Clone,PartialEq)]
pub enum MotorMode {
    NoMode,
    VelocityControl,
    PositionControl, // not implemented for now
    TorqueControl,   // not implemented for now
}