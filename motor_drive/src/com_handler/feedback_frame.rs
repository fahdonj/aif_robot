use crate::motor::MotorFeedbackProvider;

pub struct MotorFeedback {
    pub state: u8,
    pub mode: u8,
    pub velocity: i16,
}

impl MotorFeedback {
    pub fn from_provider<T: MotorFeedbackProvider>(motor: &T) -> Self {
        Self {
            state: motor.get_state() as u8,
            mode: motor.get_mode() as u8,
            velocity: motor.get_velocity() as i16,
        }
    }
}

pub struct FeedbackFrame {
    pub motors: [MotorFeedback; 4],
}

impl FeedbackFrame {
    pub fn from_providers<T: MotorFeedbackProvider>(motors: &[T; 4]) -> Self {
        Self {
            motors: [
                MotorFeedback::from_provider(&motors[0]),
                MotorFeedback::from_provider(&motors[1]),
                MotorFeedback::from_provider(&motors[2]),
                MotorFeedback::from_provider(&motors[3]),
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