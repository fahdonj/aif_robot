use crate::command::Command;
use crate::command_dispatcher::CommandDispatcher;

pub struct SerialCommandDispatcher;

impl SerialCommandDispatcher{
    pub fn new() -> Self {
        SerialCommandDispatcher {}
    }    

    fn parse(&self, message: &str) -> Command
    {
        let clean = message.trim();
        let mut tokens = clean.split(' ');

        let command = tokens.next();
        match command {
            Some("v") => {
                let arg1 = tokens.next().unwrap_or("0");
                let arg2 = tokens.next().unwrap_or("0");

                let motor1_set_vel: i8 = arg1.parse().unwrap_or(0);
                let motor2_set_vel: i8 = arg2.parse().unwrap_or(0);

                Command::SetMotorVelocity(motor1_set_vel, motor2_set_vel)
            }
            _ => {
                Command::NoCommand
            }               
        }
    }
}

impl CommandDispatcher for SerialCommandDispatcher {
    fn dispatch(&self, message: &str) {
        let command = self.parse(message);
        match command {
            Command::NoCommand => {
                //do nothing 
            }
            Command::SetMotorVelocity(_left, _right) => {
                // self.motor_driver.set_velocity(left, right);
            }
        }
    }
}