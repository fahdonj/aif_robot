#![no_std]
#![no_main]

use panic_halt as _;
use arduino_hal::simple_pwm::*;

use crate::dispatcher::{Command, CommandMessage};


// use crate::{controller::MultiMotorController, dispatcher::MessageDispatcher, motor::DcMotor};

// mod common;
mod dispatcher;
// mod controller;
// mod motor;
mod serial;

#[arduino_hal::entry]
fn main() -> ! {

    // IO
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    // let timer0 = Timer0Pwm::new(dp.TC0, Prescaler::Prescale64);    
    // let timer1 = Timer1Pwm::new(dp.TC1, Prescaler::Prescale64);

    // let motor1 = DcMotor::new(
    //     pins.d6.into_output().into_pwm(&timer0), 
    //     pins.d8.into_output(), 
    //     pins.d7.into_output());

    // let motor2 = DcMotor::new(
    //     pins.d5.into_output().into_pwm(&timer0), 
    //     pins.d3.into_output(), 
    //     pins.d4.into_output());        

    // let motor3 = DcMotor::new(
    //     pins.d10.into_output().into_pwm(&timer1), 
    //     pins.d12.into_output(), 
    //     pins.d13.into_output());

    // let motor4 = DcMotor::new(
    //     pins.d9.into_output().into_pwm(&timer1), 
    //     pins.d11.into_output(), 
    //     pins.d2.into_output());

    // let mut controller = MultiMotorController::new(motor1, motor2, motor3, motor4);
    // let mut message_dispatcher = MessageDispatcher::new();


    // Serial
    serial::set_port(arduino_hal::default_serial!(dp, pins, 9600));

    let deserialized_message = CommandMessage {
            command: Command::EnableMotor ,
            arg1: 1000,
            arg2: -2000,    
            arg3: 3000,
            arg4: -4000,         
        };

    let serialized_message = deserialized_message.serialize();

    publish_serial!("hello world \r".as_bytes());

    publish_serial!(&serialized_message);

    loop {
    }
}