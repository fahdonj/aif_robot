#[repr(C)]
pub struct CommandFromComputer {
    pub control_bits: u8, //bitfield: power_on, enable_operation, error_reset, stop, reserved(4)
    pub new_mode: u8,
    pub target_velocity: i16,
}