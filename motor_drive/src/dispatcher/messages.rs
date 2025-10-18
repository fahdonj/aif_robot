use crate::dispatcher::{Command, Status};

const SEPARATOR: u8 = b',';
const TERMINATOR: u8 = b'\r';

pub struct CommandMessage {
    pub command: Command,
    pub arg1: i16,
    pub arg2: i16,
    pub arg3: i16,
    pub arg4: i16,    
}

pub type CommandSerializedMessage = [u8; 28];

impl CommandMessage {
    pub fn serialize(&self) -> CommandSerializedMessage {
        let mut serialized: CommandSerializedMessage = [0; 28];

        serialized[0..3].copy_from_slice(&self.command.as_code());
        serialized[3] = SEPARATOR;

        fn write_i16(value: i16, buffer: &mut [u8]) {
            buffer[0] = if value < 0 {b'-'} else {b'+'};
            let mut val = value.abs() as u16;

            for i in (1..=4).rev() {
                buffer[i] = b'0' + (val % 10) as u8;
                val /= 10;
            }
        }

        write_i16(self.arg1, &mut serialized[4..9]);
        serialized[9] = SEPARATOR;

        write_i16(self.arg2, &mut serialized[10..15]);
        serialized[15] = SEPARATOR;

        write_i16(self.arg3, &mut serialized[16..21]);
        serialized[21] = SEPARATOR;

        write_i16(self.arg4, &mut serialized[22..27]);
        serialized[27] = TERMINATOR;

        serialized
    }
}

pub type ResponseSerializedMessage = [u8; 6];

pub struct ResponseMessage {
    pub command: Command,
    pub success: bool,
}

impl ResponseMessage {
    pub fn serialize(&self) -> ResponseSerializedMessage {
        let mut serialized: ResponseSerializedMessage = [0; 6];
        serialized[0..3].copy_from_slice(&self.command.as_code());
        serialized[3] = SEPARATOR;
        serialized[4] = if self.success {b'1'} else {b'0'};
        serialized[5] = TERMINATOR;
        serialized
    }
}

pub type StatusSerializedMessage = [u8; 28];

pub struct StatusMessage {
    pub status: Status,
    pub arg1: i16,
    pub arg2: i16,
    pub arg3: i16,
    pub arg4: i16,    
}

impl StatusMessage {
    pub fn serialize(&self) -> StatusSerializedMessage {
        let mut serialized: StatusSerializedMessage = [0; 28];

        serialized[0..3].copy_from_slice(&self.status.as_code());
        serialized[3] = SEPARATOR;

        fn write_i16(value: i16, buffer: &mut [u8]) {
            buffer[0] = if value < 0 {b'-'} else {b'+'};
            let mut val = value.abs() as u16;

            for i in (1..=4).rev() {
                buffer[i] = b'0' + (val % 10) as u8;
                val /= 10;
            }
        }

        write_i16(self.arg1, &mut serialized[4..9]);
        serialized[9] = SEPARATOR;

        write_i16(self.arg2, &mut serialized[10..15]);
        serialized[15] = SEPARATOR;

        write_i16(self.arg3, &mut serialized[16..21]);
        serialized[21] = SEPARATOR;

        write_i16(self.arg4, &mut serialized[22..27]);
        serialized[27] = TERMINATOR;

        serialized
    }
}
