use crate::dispatcher::Command;

pub struct DeserializedMessage {
    pub command: Command,
    pub arg1: i16,
    pub arg2: i16,
    pub arg3: i16,
    pub arg4: i16,    
}

impl DeserializedMessage {
    pub fn serialize(&self) -> &str {
        "TODO"
    }
}