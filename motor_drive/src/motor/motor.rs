pub trait Motor {
    fn power(on: bool) -> bool;
    fn set_velocity(velocity: i16) -> bool;
    fn reset() -> bool;
    fn stop() -> bool; 
}