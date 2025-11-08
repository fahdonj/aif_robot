use crate::motor::{Motor, MotorFeedbackProvider, MotorGroup};

#[repr(C)]
pub struct FeedbackToComputer {
    pub state: u8,
    pub mode: u8,
    pub velocity: i16,
    pub error: u8,
}

impl FeedbackToComputer {
    pub fn from_provider<T: MotorFeedbackProvider>(motor: &T) -> Self {
        Self {
            state: motor.get_state() as u8,
            mode: motor.get_mode() as u8,
            velocity: motor.get_velocity() as i16,
            error: motor.get_error() as u8,
        }
    }
}

#[repr(C)]
pub struct FeedbackFrame {
    pub motors: [FeedbackToComputer; 4],
}

impl FeedbackFrame {
    pub fn from_group<M1, M2, M3, M4>(motor_group: &MotorGroup<M1, M2, M3, M4>) -> Self
    where
        M1: Motor,
        M2: Motor,
        M3: Motor,
        M4: Motor,
    {
        Self {
            motors: [
                FeedbackToComputer::from_provider(&motor_group.motor1),
                FeedbackToComputer::from_provider(&motor_group.motor2),
                FeedbackToComputer::from_provider(&motor_group.motor3),
                FeedbackToComputer::from_provider(&motor_group.motor4),
            ],
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        unsafe {
            core::slice::from_raw_parts(
                self as *const FeedbackFrame as *const u8,
                core::mem::size_of::<FeedbackFrame>(),
            )
        }
    }
}


