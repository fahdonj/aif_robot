use crate::motor::Motor;

pub struct MotorGroup<M1, M2, M3, M4>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{
    pub motor1: M1,
    pub motor2: M2,
    pub motor3: M3,
    pub motor4: M4,
}

impl<M1, M2, M3, M4> MotorGroup<M1, M2, M3, M4>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{
    pub fn new(motor1: M1, motor2: M2, motor3: M3, motor4: M4) -> Self {
        Self {
            motor1,
            motor2,
            motor3,
            motor4
        }
    }
}