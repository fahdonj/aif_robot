#![no_std]
#![no_main]

use panic_halt as _;
use arduino_hal::simple_pwm::*;

use crate::{controller::{Controller, MultiMotorController}, dispatcher::MessageDispatcher, motor::DcMotor};

mod common;
mod dispatcher;
mod controller;
mod motor;
mod serial;

#[arduino_hal::entry]
fn main() -> ! {

    // IO
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    let timer0 = Timer0Pwm::new(dp.TC0, Prescaler::Prescale64);    
    let timer1 = Timer1Pwm::new(dp.TC1, Prescaler::Prescale64);

    // NOT MAPPED TO IO FOR NOW
    let motor2 = DcMotor::new(
        pins.d5.into_output().into_pwm(&timer0), 
        pins.d3.into_output(), 
        pins.d4.into_output());        

    let motor3 = DcMotor::new(
        pins.d10.into_output().into_pwm(&timer1), 
        pins.d12.into_output(), 
        pins.d13.into_output());

    let motor4 = DcMotor::new(
        pins.d9.into_output().into_pwm(&timer1), 
        pins.d11.into_output(), 
        pins.d2.into_output());
    // NOT MAPPED TO IO FOR NOW

    let motor1 = DcMotor::new(
        pins.d6.into_output().into_pwm(&timer0), 
        pins.d8.into_output(), 
        pins.d7.into_output());    

    let mut controller = MultiMotorController::new(motor1, motor2, motor3, motor4);
    let mut message_dispatcher = MessageDispatcher::new();

    // Serial
    serial::set_port(arduino_hal::default_serial!(dp, pins, 115200));

    publish_serial!("hello world \r".as_bytes());


    loop {
        let byte= read_serial_byte!();
        message_dispatcher.process(&mut controller, byte);
        
        controller.process();
    }
}