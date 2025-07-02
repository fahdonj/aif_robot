use arduino_hal::{hal::simple_pwm, port::{mode::{Output, PwmOutput}, Pin, PinOps}, simple_pwm::PwmPinOps};
use crate::motor::{Motor, MotorError, MotorState};

pub struct DcMotor<PWM: PwmPinOps<simple_pwm::Timer0Pwm>, IN1: PinOps, IN2: PinOps> {
    state : MotorState,
    set_velocity: i16,
    min_velocity: i16,
    max_velocity: i16,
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
            state: MotorState::Off,
            set_velocity: 0,
            min_velocity: -170, // RPM
            max_velocity: 170,  // RPM
            pwm_pin,
            in1_pin,
            in2_pin
        }
    }

    pub fn process(&mut self) {
        if !(self.state == MotorState::Running) {
            return;
        }
        self.set_direction(self.set_velocity > 0);

        let velocity_abs = self.set_velocity.abs() as u16;
        let pwm_duty_cycle = (velocity_abs * 255 / 170) as u8; 
        
        self.set_pwm(pwm_duty_cycle);
    }

    fn set_pwm(&mut self, duty_cycle: u8) {
        self.pwm_pin.set_duty(duty_cycle);
    }

    fn set_direction(&mut self, forward: bool) {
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
    fn power_on(&mut self) -> Result<(), MotorError> {
        match self.state {
            MotorState::Fault => Err(MotorError::Faulted),
            MotorState::Running => Err(MotorError::AlreadyPowered),
            MotorState::Off => {
                self.pwm_pin.enable();
                self.state = MotorState::Running;
                Ok(())
            }
        }
    }
    fn power_off(&mut self) -> Result<(), MotorError> {
        match self.state {
            MotorState::Fault => Err(MotorError::Faulted),
            MotorState::Off => Err(MotorError::AlreadyOff),
            MotorState::Running => {
                self.pwm_pin.disable();
                self.state = MotorState::Off;
                Ok(())
            }
        }
    }    
    fn set_velocity(&mut self, velocity: i16) -> Result<(), MotorError> {
        match self.state {
            MotorState::Fault => Err(MotorError::Faulted),
            MotorState::Off => Err(MotorError::NotPowered),
            MotorState::Running => {
                if velocity < self.min_velocity || velocity > self.max_velocity {
                    return Err(MotorError::VelocityOutOfBounds);
                }
                self.set_velocity = velocity;
                Ok(())
            }
        }
    }
    fn stop(&mut self,) -> Result<(), MotorError> {
        match self.state {
            MotorState::Fault => Err(MotorError::Faulted),
            MotorState::Off => Err(MotorError::NotPowered),
            MotorState::Running => {
                self.set_velocity = 0;
                Ok(())
            }
        }
    }    
    fn reset(&mut self) -> Result<(), MotorError> {
        match self.state {
            MotorState::Running | MotorState::Off => Err(MotorError::NotFaulted),
            MotorState::Fault => {
                self.state = MotorState::Off;
                Ok(())
            }
        }
    }
}