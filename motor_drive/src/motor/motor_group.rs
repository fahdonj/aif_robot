use crate::{com_handler::{CommandFrame, command_frame::CommandFromComputer}, motor::{Motor, MotorMode}};

pub struct MotorGroup<M1, M2, M3, M4>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{
    pub motor1: M1,
    pub motor2: M2,
    pub motor3: M3,
    pub motor4: M4,
}

impl<M1, M2, M3, M4> MotorGroup<M1, M2, M3, M4>
where
    M1: Motor,
    M2: Motor,
    M3: Motor,
    M4: Motor,
{
    pub fn new(motor1: M1, motor2: M2, motor3: M3, motor4: M4) -> Self {
        Self {
            motor1,
            motor2,
            motor3,
            motor4
        }
    }

    pub fn handle_command(&mut self, command_frame: CommandFrame) {
        apply_command_to_motor(&mut self.motor1, &command_frame.motors[0]);
        apply_command_to_motor(&mut self.motor2, &command_frame.motors[1]);
        apply_command_to_motor(&mut self.motor3, &command_frame.motors[2]);
        apply_command_to_motor(&mut self.motor4, &command_frame.motors[3]);
    }

    pub fn run(&mut self) {
        self.motor1.run();
        self.motor2.run();
        self.motor3.run();
        self.motor4.run();
    }

}

fn apply_command_to_motor<T: Motor>(motor: &mut T, command: &CommandFromComputer) {
    if command.power_on() {
        motor.power_on();
    } else {
        motor.power_off();
    }

    if command.reset_fault() {
        motor.reset_fault();
    }

    if command.stop() {
        motor.stop();
    }

    if let Some(mode) = MotorMode::from_u8(command.new_mode) {
        motor.request_mode_change(mode);
    }

    motor.set_target_velocity(command.target_velocity);
}