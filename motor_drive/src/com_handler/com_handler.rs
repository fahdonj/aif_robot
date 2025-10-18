use crate::motor::{MotorFeedbackProvider, MotorMode, MotorState};

const FRAME_SIZE: usize = 16 + 1 + 1; // 16 bytes for motors + 1 byte ID + 1 byte CRC

pub struct ComHandler {
    frame_id : u8,
}

impl ComHandler {
    pub fn new() -> Self {
        ComHandler{frame_id : 0}
    }

    pub fn send_feedback<T: MotorFeedbackProvider>(&mut self, motors: &[T; 4]) {
        ;
    }

    fn build_feedback_frame<T: MotorFeedbackProvider>(&mut self, motors: &[T; 4]) -> [u8; FRAME_SIZE] {
        [0; FRAME_SIZE]
    }


    fn compute_crc(&self, data: &[u8]) -> u8 {
        0
    }

    fn next_frame_id(&mut self) -> u8 {
        0
    }    
}