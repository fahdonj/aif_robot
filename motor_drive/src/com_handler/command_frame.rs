#[derive(Copy,Clone,PartialEq)]
#[repr(C)]
pub struct CommandFromComputer {
    pub control_bits: u8, //bitfield: power_on, enable_operation, reset_fault, stop, reserved(4)
    pub new_mode: u8,
    pub target_velocity: i16,
}

impl Default for CommandFromComputer {
    fn default() -> Self {
        Self {
            control_bits: 0,
            new_mode: 0,
            target_velocity: 0,
        }
    }
}

impl CommandFromComputer {
    pub fn power_on(&self) -> bool {
        self.control_bits & (1 << 0) != 0
    }
    pub fn enable_operation(&self) -> bool {
        self.control_bits & (1 << 1) != 0
    }
    pub fn reset_fault(&self) -> bool {
        self.control_bits & (1 << 2) != 0
    }
    pub fn stop(&self) -> bool {
        self.control_bits & (1 << 3) != 0
    }
}

#[repr(C)]
pub struct CommandFrame {
    pub motors: [CommandFromComputer; 2],
}

impl Default for CommandFrame {
    fn default() -> Self {
        Self {
            motors: [CommandFromComputer::default(); 2],
        }
    }
}