#[derive(Copy,Clone,PartialEq)]
pub enum MotorState {
    Idle = 0,
    Running = 1,
    Fault = 2
}