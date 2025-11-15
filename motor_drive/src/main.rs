#![no_std]
#![no_main]

use panic_halt as _;
use arduino_hal::simple_pwm::*;
use crate::{com_handler::ComHandler, motor::{DcMotor, MotorGroup}};

mod motor;
mod com_handler;
mod serial;

#[arduino_hal::entry]
fn main() -> ! {
    // IO
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    // Serial
    serial::set_port(arduino_hal::default_serial!(dp, pins, 115200));

    // Timers for PWM
    let timer0 = Timer0Pwm::new(dp.TC0, Prescaler::Prescale64);      
    
    // Motor group
    let mut motor_group = build_motor_group!(pins, timer0);

    // Com handler
    let mut com_handler = ComHandler::new();

    loop {
        com_handler.run(&mut motor_group);
        motor_group.run();
    }
}

#[macro_export]
macro_rules! build_motor_group {
    ($pins:expr, $timer0:expr) => {{

        let motor1 = DcMotor::new(
            $pins.d6.into_output().into_pwm(&$timer0), 
            $pins.d8.into_output(), 
            $pins.d7.into_output(),
            $pins.d2.into_floating_input(),
            $pins.d4.into_floating_input());

        let motor2 = DcMotor::new(
            $pins.d5.into_output().into_pwm(&$timer0), 
            $pins.d9.into_output(), 
            $pins.d10.into_output(),
            $pins.d3.into_floating_input(), 
            $pins.d12.into_floating_input());           

        MotorGroup::new(motor1, motor2)
    }};
}