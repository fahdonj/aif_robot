#![no_std]
#![no_main]

use panic_halt as _;
mod dispatcher;
mod controller;
mod motor;
mod serial;

use arduino_hal::simple_pwm::*;
use crate::{controller::{AnyController, ArrayOfControllers, MockMotorController}, dispatcher::MessageDispatcher, motor::{DcMotor, Motor}, serial::SerialCommunication};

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

    // Motor control first tests
    let timer0 = Timer0Pwm::new(dp.TC0, Prescaler::Prescale64);
    let in1_pin = pins.d8.into_output();
    let in2_pin = pins.d7.into_output();
    let pwm_pin = pins.d5.into_output().into_pwm(&timer0);
    let mut motor = DcMotor::new(pwm_pin, in1_pin, in2_pin);

    motor.set_direction(true);
    motor.power(true);
    motor.set_pwm(255);
    arduino_hal::delay_ms(3000);
    motor.set_pwm(0);
    arduino_hal::delay_ms(1000);
    motor.set_direction(false);
    motor.set_pwm(127);
    arduino_hal::delay_ms(3000);
    motor.power(false);    

    loop {
        serial_com.process(&mut controllers);
    }
}