pub enum MotorError {
    NotPowered,
    AlreadyPowered,
    AlreadyOff,
    Faulted,
    NotFaulted,
    VelocityOutOfBounds
}