use crate::{controller::Controller, dispatcher::{status, Command, CommandMessage, Status, StatusMessage}, motor::Motor, publish_serial};

macro_rules! set_motor_power {
    ($motor:expr, $arg:expr) => {
        if $arg == 0 {
            $motor.power_off();

        } else if $arg == 1 {
            $motor.power_on();

        } //TODO: add else statement to handle not covered options
    };
}

pub struct MultiMotorController<M1, M2, M3, M4>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{
    motor1: M1,
    motor2: M2,
    motor3: M3,
    motor4: M4,
}

impl<M1, M2, M3, M4> MultiMotorController<M1, M2, M3, M4>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{
    pub fn new(motor1: M1, motor2: M2, motor3: M3, motor4: M4) -> Self {
        MultiMotorController{
            motor1,
            motor2,
            motor3,
            motor4
        }
    }
}

impl<M1, M2, M3, M4> Controller for MultiMotorController<M1, M2, M3, M4>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{
    fn accept_and_handle(&mut self, deserialized_message: &CommandMessage) -> bool {
        if deserialized_message.command == Command::SetMotorVelocity {
            self.motor1.set_velocity(deserialized_message.arg1);
            self.motor2.set_velocity(deserialized_message.arg2);
            self.motor3.set_velocity(deserialized_message.arg3);
            self.motor4.set_velocity(deserialized_message.arg4);
        
        } else if deserialized_message.command == Command::EnableMotor {
            set_motor_power!(self.motor1, deserialized_message.arg1);                                
            set_motor_power!(self.motor2, deserialized_message.arg2);
            set_motor_power!(self.motor3, deserialized_message.arg3);
            set_motor_power!(self.motor4, deserialized_message.arg4);
        
        } else if deserialized_message.command == Command::ResetMotor {
            self.motor1.reset();
            self.motor2.reset();
            self.motor3.reset();
            self.motor4.reset();
        
        } else {
            return false;
        }
        true
    }

    fn process(&mut self) {
        self.motor1.process();
        self.motor2.process();
        self.motor3.process();
        self.motor4.process();

        let velocity_status = StatusMessage {
            status: Status::MotorVelocity,
            arg1: self.motor1.get_velocity(),
            arg2: self.motor2.get_velocity(),
            arg3: self.motor3.get_velocity(),
            arg4: self.motor4.get_velocity(),
        };
        //publish_serial!(&velocity_status.serialize());

    }
}