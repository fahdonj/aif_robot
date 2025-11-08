use crate::{com_handler::FeedbackFrame, motor::{Motor, MotorGroup}, read_serial_byte, send_serial_bytes};

const PAYLOAD_SIZE: usize = core::mem::size_of::<FeedbackFrame>(); // 20 bytes
const FRAME_ID_SIZE: usize = 2;
const FRAME_SIZE: usize = 1 + FRAME_ID_SIZE + PAYLOAD_SIZE + 1; // 1 byte for START_MARKER and 1 byte for Checksum
const START_MARKER: u8 = 0xAA;

pub struct ComHandler {
    frame_id : u16,
    first_run : bool,
    bytearray : [u8; FRAME_SIZE],
    bytearray_index : usize,
}

impl ComHandler {
    pub fn new() -> Self {
        ComHandler{
            frame_id : 0,
            first_run : true,
            bytearray : [0; FRAME_SIZE],
            bytearray_index : 0,
        }
    }

    pub fn run<M1, M2, M3, M4>(&mut self, motor_group: &MotorGroup<M1, M2, M3, M4>) 
    where
        M1: Motor,
        M2: Motor,
        M3: Motor,
        M4: Motor,  

    {
        if self.first_run {
            self.send_feedback(motor_group);
            self.first_run = false;
        }

        if self.handle_rx() {
            self.send_feedback(motor_group);
        }
    }

    fn handle_rx(&mut self) -> bool {

        let Some(byte) = read_serial_byte!() else { return false; };

        self.bytearray[self.bytearray_index] = byte;
        self.bytearray_index += 1;

        if self.bytearray_index == 1 && byte != START_MARKER {
            self.reset_bytearray();
            return false;
        }

        let mut result = false;

        if self.bytearray_index >= FRAME_SIZE {
            let payload = &self.bytearray[1..FRAME_SIZE - 1];
            let received_checksum = self.bytearray[FRAME_SIZE - 1];
            let computed_checksum = self.compute_xorchecksum8(payload);

            if computed_checksum == received_checksum {
                // Valid frame received — TODO: parse it
                result = true; // tmp for testing
            }

            self.reset_bytearray();
        }
        result
    }

    fn send_feedback<M1, M2, M3, M4>(&mut self, motor_group: &MotorGroup<M1, M2, M3, M4>)
    where
        M1: Motor,
        M2: Motor,
        M3: Motor,
        M4: Motor,    
    
    {
        let frame = self.build_feedback_frame(motor_group);

        send_serial_bytes!(&frame);
        
        self.frame_id = self.next_frame_id();
    }

    fn build_feedback_frame<M1, M2, M3, M4>(&mut self, motor_group: &MotorGroup<M1, M2, M3, M4>) -> [u8; FRAME_SIZE] 
    where
        M1: Motor,
        M2: Motor,
        M3: Motor,
        M4: Motor,    
    {
        let feedback_frame = FeedbackFrame::from_group(motor_group);
        let frame_id_bytes = self.frame_id.to_be_bytes();

        let mut payload = [0u8; PAYLOAD_SIZE + FRAME_ID_SIZE];
        payload[0..2].copy_from_slice(&frame_id_bytes);
        payload[2..].copy_from_slice(feedback_frame.as_bytes());

        let checksum = self.compute_xorchecksum8(&payload);

        let mut frame = [0u8; FRAME_SIZE];
        frame[0] = START_MARKER;
        frame[1..1 + payload.len()].copy_from_slice(&payload);
        frame[FRAME_SIZE - 1] = checksum;

        frame
    }


    fn compute_xorchecksum8(&self, data: &[u8]) -> u8 {
        let mut checksum: u8 = 0;
        for &byte in data {
            checksum^=byte;
        }
        checksum
    }    

    fn next_frame_id(&mut self) -> u16 {
        self.frame_id + 1
    }

    fn reset_bytearray(&mut self) {
        self.bytearray.fill(0);
        self.bytearray_index = 0;
    }    
}