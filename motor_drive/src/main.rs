#![no_std]
#![no_main]

use panic_halt as _;
mod common;
mod dispatcher;
mod controller;
mod motor;
mod serial;

use arduino_hal::simple_pwm::*;

use crate::{controller::{Controller, MultiMotorController}, dispatcher::MessageDispatcher, motor::DcMotor, serial::SerialCommunication};

#[arduino_hal::entry]
fn main() -> ! {

    //IO
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    // Serial
    let serial_port = arduino_hal::default_serial!(dp, pins, 9600);
    let mut serial_com= SerialCommunication::new(serial_port, MessageDispatcher::new());

    // Motor
    let timer0 = Timer0Pwm::new(dp.TC0, Prescaler::Prescale64);    
    let timer1 = Timer1Pwm::new(dp.TC1, Prescaler::Prescale64);

    let motor1 = DcMotor::new(
        pins.d6.into_output().into_pwm(&timer0), 
        pins.d8.into_output(), 
        pins.d7.into_output());
    
    // NO HARDWARE CONNECTION (just for tests)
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
    // NO HARDWARE CONNECTION (just for tests)
    
    let mut controller = MultiMotorController::new(motor1, motor2, motor3, motor4);

    loop {
        serial_com.process(&mut controller);
        controller.process(&mut serial_com);
    }
}