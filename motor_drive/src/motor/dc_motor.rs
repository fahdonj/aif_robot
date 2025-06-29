use crate::motor::motor::Motor;
pub struct DcMotor;

impl DcMotor {
    pub fn new() -> Self {
        DcMotor{}
    }

    pub fn set_pwm(percentage_duty_cycle: u16) {
        ;
    }
}

impl Motor for  DcMotor {
    fn power(on: bool) -> bool {
        false
    }
    fn set_velocity(velocity: i16) -> bool {
        false
    }
    fn reset() -> bool {
        false
    }
    fn stop() -> bool {
        false
    }
}
