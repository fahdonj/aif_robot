use arduino_hal::{hal::simple_pwm, port::{mode::{Output, PwmOutput}, Pin, PinOps}, simple_pwm::PwmPinOps};
use crate::motor::Motor;

pub struct DcMotor<PWM: PwmPinOps<simple_pwm::Timer0Pwm>, IN1: PinOps, IN2: PinOps> {
    pwm_pin: Pin<PwmOutput<simple_pwm::Timer0Pwm>,PWM>,
    in1_pin: Pin<Output, IN1>,
    in2_pin: Pin<Output, IN2>,
}

impl <PWM: PwmPinOps<simple_pwm::Timer0Pwm>, IN1: PinOps, IN2: PinOps> DcMotor<PWM, IN1, IN2>{
    pub fn new(
        pwm_pin: Pin<PwmOutput<simple_pwm::Timer0Pwm>,PWM>,
        in1_pin: Pin<Output, IN1>,
        in2_pin: Pin<Output, IN2>) -> Self {

        DcMotor{
            pwm_pin,
            in1_pin,
            in2_pin
        }
    }

    pub fn set_pwm(&mut self, duty_cycle: u8) {
        self.pwm_pin.set_duty(duty_cycle);
    }

    pub fn set_direction(&mut self, forward: bool) {
        if forward {
            self.in1_pin.set_high();
            self.in2_pin.set_low();              
        } else {
            self.in1_pin.set_low();
            self.in2_pin.set_high();             
        }
    }
}

impl <PWM: PwmPinOps<simple_pwm::Timer0Pwm>, IN1: PinOps, IN2: PinOps> Motor for  DcMotor<PWM, IN1, IN2> {
    fn power(&mut self, on: bool) -> bool {
        if on {
            self.pwm_pin.enable();
        } else {
            self.pwm_pin.disable();
        } 
        on
    }
    fn set_velocity(&mut self, velocity: i16) -> bool {
        false
    }
    fn reset(&mut self) -> bool {
        false
    }
    fn stop(&mut self,) -> bool {
        false
    }
}