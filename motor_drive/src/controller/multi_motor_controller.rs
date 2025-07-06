use crate::{controller::Controller, dispatcher::{Command, DeserializedMessage}, motor::Motor, serial::SerialPublisher};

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
    fn accept_and_handle(&mut self, deserialized_message: &DeserializedMessage) -> bool {
        if !(deserialized_message.command == Command::SetMotorVelocity) {
            return false
        }

        self.motor1.set_velocity(deserialized_message.arg1);
        self.motor2.set_velocity(deserialized_message.arg2);
        self.motor3.set_velocity(deserialized_message.arg3);
        self.motor4.set_velocity(deserialized_message.arg4);

        true
    }

    fn process<S: SerialPublisher>(&mut self, serial: &mut S) {
        self.motor1.process();
        self.motor2.process();
        self.motor3.process();
        self.motor4.process();
    }
}