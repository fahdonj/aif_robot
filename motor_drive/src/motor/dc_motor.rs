use core::marker::PhantomData;

use arduino_hal::{port::{mode::{Output, PwmOutput}, Pin, PinOps}, simple_pwm::PwmPinOps};
use crate::motor::{Motor, MotorFeedbackProvider, MotorMode, MotorState, MotorError};

pub struct DcMotor<TC, PWM: PwmPinOps<TC>, IN1: PinOps, IN2: PinOps> 
{
    state : MotorState,
    mode : MotorMode,
    error : MotorError,
    set_velocity: i16,
    act_velocity: i16,
    max_velocity: i16,
    pwm_pin: Pin<PwmOutput<TC>,PWM>,
    in1_pin: Pin<Output, IN1>,
    in2_pin: Pin<Output, IN2>,
    _timer: PhantomData<TC>,
}

impl<TC, PWM: PwmPinOps<TC>, IN1: PinOps, IN2: PinOps> Motor for  DcMotor<TC, PWM, IN1, IN2> {
    fn power_on(&mut self) {
        match self.state {
            MotorState::Running => {}
            MotorState::Fault => {}            
            MotorState::Idle => {
                self.pwm_pin.enable();
                self.state = MotorState::Running;
            }
        }
    }

    fn power_off(&mut self) {
        match self.state {
            MotorState::Idle => {}
            MotorState::Fault => {}            
            MotorState::Running => {
                self.pwm_pin.disable();
                self.state = MotorState::Idle;
            }
        }
    }  

    fn is_powered(&self) -> bool {
        self.state == MotorState::Running
    }
      
    fn set_target_velocity(&mut self, velocity: i16) {
        match self.state {
            MotorState::Idle => {}
            MotorState::Fault => {}
            MotorState::Running => {
                if velocity.abs() > self.max_velocity {
                    return;
                }
                self.set_velocity = velocity;
            }
        }
    }

    fn set_mode(&mut self, mode: MotorMode) {
        ;
    }
    
    fn stop(&mut self) {
        match self.state {
            MotorState::Idle => {}
            MotorState::Fault => {}                       
            MotorState::Running => {
                self.set_velocity = 0;
            }
        }
    }  
      
    fn reset_fault(&mut self) {
        match self.state {
            MotorState::Idle => {}
            MotorState::Running => {}      
            MotorState::Fault => {
                self.state = MotorState::Idle;
            }
        }
    }

    fn update(&mut self) {
        if !(self.state == MotorState::Running) {
            return;
        }
        self.set_direction(self.set_velocity > 0);

        let velocity_abs = self.set_velocity.abs() as u16;
        let pwm_duty_cycle = (velocity_abs * 255 / self.max_velocity as u16) as u8;
        
        self.set_pwm(pwm_duty_cycle);
    }
}

impl<TC, PWM: PwmPinOps<TC>, IN1: PinOps, IN2: PinOps> MotorFeedbackProvider for  DcMotor<TC, PWM, IN1, IN2> {

    fn get_state(&self) -> MotorState {
        self.state
    }

    fn get_mode(&self) -> MotorMode {
        self.mode
    }

    fn get_velocity(&self) -> i16 {
        self.act_velocity
    }

    fn get_error(&self) -> MotorError {
        self.error
    }
}

impl<TC, PWM: PwmPinOps<TC>, IN1: PinOps, IN2: PinOps> DcMotor<TC, PWM, IN1, IN2>{
    pub fn new(
        pwm_pin: Pin<PwmOutput<TC>,PWM>,
        in1_pin: Pin<Output, IN1>,
        in2_pin: Pin<Output, IN2>) -> Self {

        DcMotor{
            state: MotorState::Fault,
            mode: MotorMode::NoMode,
            error: MotorError::NoError,
            set_velocity: 0,
            act_velocity: 0,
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