use core::marker::PhantomData;

use arduino_hal::{port::{mode::{Output, PwmOutput}, Pin, PinOps}, simple_pwm::PwmPinOps};
use crate::{common::State, motor::{Motor, MotorError}};

pub struct DcMotor<TC, PWM: PwmPinOps<TC>, IN1: PinOps, IN2: PinOps> 
{
    state : State,
    set_velocity: i16,
    max_velocity: i16,
    pwm_pin: Pin<PwmOutput<TC>,PWM>,
    in1_pin: Pin<Output, IN1>,
    in2_pin: Pin<Output, IN2>,
    _timer: PhantomData<TC>,
}

impl<TC, PWM: PwmPinOps<TC>, IN1: PinOps, IN2: PinOps> DcMotor<TC, PWM, IN1, IN2>{
    pub fn new(
        pwm_pin: Pin<PwmOutput<TC>,PWM>,
        in1_pin: Pin<Output, IN1>,
        in2_pin: Pin<Output, IN2>) -> Self {

        DcMotor{
            state: State::Idle,
            set_velocity: 0,
            max_velocity: 170,  // RPM
            pwm_pin,
            in1_pin,
            in2_pin,
            _timer: PhantomData
        }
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

impl<TC, PWM: PwmPinOps<TC>, IN1: PinOps, IN2: PinOps> Motor for  DcMotor<TC, PWM, IN1, IN2> {
    fn power_on(&mut self) -> Result<(), MotorError> {
        match self.state {
            State::Fault => Err(MotorError::Faulted),
            State::Running => Err(MotorError::AlreadyPowered),
            State::Idle => {
                self.pwm_pin.enable();
                self.state = State::Running;
                Ok(())
            }
        }
    }

    fn power_off(&mut self) -> Result<(), MotorError> {
        match self.state {
            State::Fault => Err(MotorError::Faulted),
            State::Idle => Err(MotorError::AlreadyOff),
            State::Running => {
                self.pwm_pin.disable();
                self.state = State::Idle;
                Ok(())
            }
        }
    }  
      
    fn set_velocity(&mut self, velocity: i16) -> Result<(), MotorError> {
        match self.state {
            State::Fault => Err(MotorError::Faulted),
            State::Idle => Err(MotorError::NotPowered),
            State::Running => {
                if velocity.abs() > self.max_velocity {
                    return Err(MotorError::VelocityOutOfBounds);
                }
                self.set_velocity = velocity;
                Ok(())
            }
        }
    }
    
    fn stop(&mut self,) -> Result<(), MotorError> {
        match self.state {
            State::Fault => Err(MotorError::Faulted),
            State::Idle => Err(MotorError::NotPowered),
            State::Running => {
                self.set_velocity = 0;
                Ok(())
            }
        }
    }  
      
    fn reset(&mut self) -> Result<(), MotorError> {
        match self.state {
            State::Running | State::Idle => Err(MotorError::NotFaulted),
            State::Fault => {
                self.state = State::Idle;
                Ok(())
            }
        }
    }

    fn process(&mut self) {
        if !(self.state == State::Running) {
            return;
        }
        self.set_direction(self.set_velocity > 0);

        let velocity_abs = self.set_velocity.abs() as u16;
        let pwm_duty_cycle = (velocity_abs * 255 / self.max_velocity as u16) as u8;
        
        self.set_pwm(pwm_duty_cycle);
    }

    fn get_velocity(&self) -> i16 {
        self.set_velocity
    }
}