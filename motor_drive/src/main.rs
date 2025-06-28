#![no_std]
#![no_main]

use panic_halt as _;
mod serial_communication;
mod dispatcher;
mod message_dispatcher;
mod deserialized_message;
mod command;
mod controller;
mod mock_motor_controller;
mod serial_publisher;
mod any_controller;
mod array_of_controllers;
use crate::{array_of_controllers::ArrayOfControllers ,any_controller::AnyController, controller::Controller, message_dispatcher::MessageDispatcher, mock_motor_controller::MockMotorController, serial_communication::SerialCommunication, serial_publisher::SerialPublisher};


#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let serial_handle = arduino_hal::default_serial!(dp, pins, 9600);

    let mut controllers : ArrayOfControllers = [ 
        AnyController::MockMotorController(MockMotorController::new("Motor1")),
        AnyController::MockMotorController(MockMotorController::new("Motor2")), 
        AnyController::MockMotorController(MockMotorController::new("Motor3")),
        AnyController::MockMotorController(MockMotorController::new("Motor4"))
    ];

    let message_dispatcher = MessageDispatcher::new();
    let mut serial_com = SerialCommunication::new(serial_handle, message_dispatcher);

    loop {
        serial_com.process(&mut controllers);
    }
}