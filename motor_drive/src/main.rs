#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]

mod motor;
mod com_handler;
mod serial;
mod utils;

use panic_halt as _;
use arduino_hal::simple_pwm::*;
use crate::{
    com_handler::ComHandler,
    motor::{DcMotor, MotorGroup}
};

#[arduino_hal::entry]
fn main() -> ! {
    // --- Initialize peripherals ---
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    // --- Initialize the millis timer ---
    utils::millis_init(dp.TC0);

    // --- Enable interrupts globally ---
    unsafe { avr_device::interrupt::enable() };    

    // --- Serial setup ---
    set_port!(arduino_hal::default_serial!(dp, pins, 115200));    

    // --- PWM Timer setup ---
    let timer3 = Timer3Pwm::new(dp.TC3, Prescaler::Prescale64);
    
    // --- Motors ---
    let mut motor_group = build_motor_group!(pins, timer3);

    // --- Communication handler ---
    let mut com_handler = ComHandler::new();

    // --- Main loop ---
    loop {
        com_handler.run(&mut motor_group);
        motor_group.run();
    }
}

// ----------------- Helper Functions -----------------
#[macro_export]
macro_rules! build_motor_group {
    ($pins:expr, $timer3:expr) => {{

        let motor1 = DcMotor::new(
            $pins.d2.into_output().into_pwm(&$timer3), 
            $pins.d22.into_output(), 
            $pins.d23.into_output(),
            $pins.d18.into_floating_input(),
            $pins.d30.into_floating_input());

        let motor2 = DcMotor::new(
            $pins.d3.into_output().into_pwm(&$timer3), 
            $pins.d24.into_output(), 
            $pins.d25.into_output(),
            $pins.d19.into_floating_input(),
            $pins.d31.into_floating_input());

        MotorGroup::new(motor1, motor2)
    }};
}