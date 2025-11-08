use crate::{com_handler::{CommandFrame, FeedbackFrame, command_frame::CommandFromComputer}, motor::{Motor, MotorGroup}, read_serial_byte, send_serial_bytes};

const START_MARKER: u8 = 0xAA;
const FRAME_ID_SIZE: usize = 2;
const FEEDBACK_PAYLOAD_SIZE: usize = core::mem::size_of::<FeedbackFrame>(); // 20 bytes
const FEEDBACK_FRAME_SIZE: usize = 1 + FRAME_ID_SIZE + FEEDBACK_PAYLOAD_SIZE + 1; // 1 byte for START_MARKER and 1 byte for Checksum
const COMMAND_PAYLOAD_SIZE: usize = core::mem::size_of::<CommandFrame>(); // 16 bytes
const COMMAND_FRAME_SIZE: usize = 1 + FRAME_ID_SIZE + COMMAND_PAYLOAD_SIZE + 1; // 1 byte for START_MARKER and 1 byte for Checksum

pub struct ComHandler {
    frame_id : u16,
    first_run : bool,
    bytearray : [u8; COMMAND_FRAME_SIZE],
    bytearray_index : usize,
}

impl ComHandler {
    pub fn new() -> Self {
        ComHandler{
            frame_id : 0,
            first_run : true,
            bytearray : [0; COMMAND_FRAME_SIZE],
            bytearray_index : 0,
        }
    }

    pub fn run<M1, M2, M3, M4>(&mut self, motor_group: &mut MotorGroup<M1, M2, M3, M4>) 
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

        if let Some(new_command) = self.handle_rx() {
            motor_group.handle_command(new_command);
            self.send_feedback(motor_group);
        }
    }

    fn handle_rx(&mut self) -> Option<CommandFrame> {

        let Some(byte) = read_serial_byte!() else { return None; };

        self.bytearray[self.bytearray_index] = byte;
        self.bytearray_index += 1;

        if self.bytearray_index == 1 && byte != START_MARKER {
            self.reset_bytearray();
            return None;
        }

        if self.bytearray_index >= COMMAND_FRAME_SIZE {
            let payload = &self.bytearray[1..COMMAND_FRAME_SIZE - 1];
            let received_checksum = self.bytearray[COMMAND_FRAME_SIZE - 1];
            let computed_checksum = self.compute_xorchecksum8(payload);

            if computed_checksum == received_checksum {
                // Valid frame received
                let payload = &self.bytearray[1+FRAME_ID_SIZE..COMMAND_FRAME_SIZE - 1]; // remove frame id before parsing
                let command = self.parse_command_frame(payload);

                self.reset_bytearray();
                return command;
            }

            // Invalid checksum
            self.reset_bytearray();
        }
        None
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

    fn build_feedback_frame<M1, M2, M3, M4>(&mut self, motor_group: &MotorGroup<M1, M2, M3, M4>) -> [u8; FEEDBACK_FRAME_SIZE] 
    where
        M1: Motor,
        M2: Motor,
        M3: Motor,
        M4: Motor,    
    {
        let feedback_frame = FeedbackFrame::from_group(motor_group);
        let frame_id_bytes = self.frame_id.to_be_bytes();

        let mut payload = [0u8; FEEDBACK_PAYLOAD_SIZE + FRAME_ID_SIZE];
        payload[0..2].copy_from_slice(&frame_id_bytes);
        payload[2..].copy_from_slice(feedback_frame.as_bytes());

        let checksum = self.compute_xorchecksum8(&payload);

        let mut frame = [0u8; FEEDBACK_FRAME_SIZE];
        frame[0] = START_MARKER;
        frame[1..1 + payload.len()].copy_from_slice(&payload);
        frame[FEEDBACK_FRAME_SIZE - 1] = checksum;

        frame
    }

    fn parse_command_frame(&self, frame: &[u8]) -> Option<CommandFrame> {
        if frame.len() != COMMAND_PAYLOAD_SIZE {
            return None;
        }

        let mut command = CommandFrame::default();

        let command_size = COMMAND_PAYLOAD_SIZE / 4;
        for i in 0..4 {
            let start = i * command_size;
            let end = start + command_size;

            let chunk = &frame[start..end];
            let control_bits = chunk[0];
            let new_mode = chunk[1];
            let target_velocity = i16::from_le_bytes([chunk[2], chunk[3]]);

            command.motors[i] = CommandFromComputer {
                control_bits,
                new_mode,
                target_velocity,
            };
        }
        Some(command)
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