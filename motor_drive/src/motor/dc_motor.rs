use core::marker::PhantomData;

use arduino_hal::{port::{mode::{Input, Output, PwmOutput, Floating}, Pin, PinOps}, simple_pwm::PwmPinOps};
use crate::motor::{Motor, MotorFeedbackProvider, MotorMode, MotorState, MotorError};

pub struct DcMotor<TC, PWM, IN1, IN2, ENC_A, ENC_B>
where
    PWM: PwmPinOps<TC>,
    IN1: PinOps,
    IN2: PinOps,
    ENC_A: PinOps,
    ENC_B: PinOps,
{
    state: MotorState, 
    mode: MotorMode, 
    error: MotorError,
    requested_mode: Option<MotorMode>,       
    set_velocity: i16,
    act_velocity: i16,
    max_velocity: i16,

    pwm_pin: Pin<PwmOutput<TC>,PWM>,
    in1_pin: Pin<Output, IN1>,
    in2_pin: Pin<Output, IN2>,
    enc_a_pin: Pin<Input<Floating>, ENC_A>,
    enc_b_pin: Pin<Input<Floating>, ENC_B>,    
    _timer: PhantomData<TC>,
}

 impl<TC, PWM, IN1, IN2, ENC_A, ENC_B> Motor for DcMotor<TC, PWM, IN1, IN2, ENC_A, ENC_B>
where
    PWM: PwmPinOps<TC>,
    IN1: PinOps,
    IN2: PinOps,
    ENC_A: PinOps,
    ENC_B: PinOps,
{
    fn power_on(&mut self) {
        if self.state != MotorState::Idle {
            return;
        }

        if self.mode == MotorMode::NoMode {
            self.set_error(MotorError::NoModeSelected);
            return;
        }

        self.pwm_pin.enable();
        self.state = MotorState::Running;
    }

    fn power_off(&mut self) {
        if self.state != MotorState::Running {
            return;
        }

        self.pwm_pin.disable();
        self.state = MotorState::Idle;  
    }

    fn is_powered(&self) -> bool {
        self.state == MotorState::Running
    }
      
    fn set_target_velocity(&mut self, velocity: i16) {
        if self.state != MotorState::Running {
            return;
        }
        if velocity.abs() > self.max_velocity {
            return;
        }

        self.set_velocity = velocity;
        self.act_velocity = velocity; // temp
    }

    fn request_mode_change(&mut self, new_mode: MotorMode) {
        self.requested_mode = Some(new_mode);
    }
    
    fn stop(&mut self) {
        if self.state != MotorState::Running {
            return;
        }

        self.set_velocity = 0;
        self.act_velocity = 0; // temp
    }
      
    fn reset_fault(&mut self) {
        if self.state != MotorState::Fault {
            return;
        }
        self.state = MotorState::Idle;
        self.error = MotorError::NoError;
        self.set_velocity = 0;
        self.act_velocity = 0;
    }

    fn run(&mut self) {
        if let Some(new_mode) = self.requested_mode {
            if self.state == MotorState::Idle {
                self.mode = new_mode;
                self.requested_mode = None;
            }
        }

        if self.state != MotorState::Running {
            return;
        }
        
        self.set_direction(self.set_velocity > 0);

        let velocity_abs = self.set_velocity.abs() as u16;
        let pwm_duty_cycle = (velocity_abs * 255 / self.max_velocity as u16) as u8;
        
        self.set_pwm(pwm_duty_cycle);
    }
}

impl<TC, PWM, IN1, IN2, ENC_A, ENC_B> MotorFeedbackProvider for  DcMotor<TC, PWM, IN1, IN2, ENC_A, ENC_B>
where
    PWM: PwmPinOps<TC>,
    IN1: PinOps,
    IN2: PinOps,
    ENC_A: PinOps,
    ENC_B: PinOps,
{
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

impl<TC, PWM, IN1, IN2, ENC_A, ENC_B> DcMotor<TC, PWM, IN1, IN2, ENC_A, ENC_B>
where
    PWM: PwmPinOps<TC>,
    IN1: PinOps,
    IN2: PinOps,
    ENC_A: PinOps,
    ENC_B: PinOps,
{    
    pub fn new(
        pwm_pin: Pin<PwmOutput<TC>,PWM>,
        in1_pin: Pin<Output, IN1>,
        in2_pin: Pin<Output, IN2>,
        enc_a_pin: Pin<Input<Floating>, ENC_A>,
        enc_b_pin: Pin<Input<Floating>, ENC_B>) -> Self {

        DcMotor{
            state: MotorState::Fault,
            mode: MotorMode::NoMode,
            error: MotorError::NoError,
            requested_mode: None,
            set_velocity: 0,
            act_velocity: 0,
            max_velocity: 170,  // RPM
            pwm_pin,
            in1_pin,
            in2_pin,
            enc_a_pin,
            enc_b_pin,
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

    fn set_error(&mut self, error: MotorError) {
        self.state = MotorState::Fault;
        self.error = error;
    }
}