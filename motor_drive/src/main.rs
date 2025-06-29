#![no_std]
#![no_main]

use panic_halt as _;
mod dispatcher;
mod controller;
mod motor;
mod serial;

use arduino_hal::simple_pwm::*;
use crate::{controller::{AnyController, ArrayOfControllers, MockMotorController}, dispatcher::MessageDispatcher, serial::SerialCommunication};

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let serial_port = arduino_hal::default_serial!(dp, pins, 9600);

    let mut controllers : ArrayOfControllers = [ 
        AnyController::MockMotorController(MockMotorController::new("Motor1")),
        AnyController::MockMotorController(MockMotorController::new("Motor2")), 
        AnyController::MockMotorController(MockMotorController::new("Motor3")),
        AnyController::MockMotorController(MockMotorController::new("Motor4"))
    ];

    let mut serial_com = SerialCommunication::new(serial_port, MessageDispatcher::new());

    // pins needed to control a motor 
    let timer0 = Timer0Pwm::new(dp.TC0, Prescaler::Prescale64);
    let mut _in1_pin = pins.d8.into_output();
    let mut _in2_pin = pins.d7.into_output();
    let mut _pwm_pin = pins.d5.into_output().into_pwm(&timer0);

    loop {
        serial_com.process(&mut controllers);
    }
}