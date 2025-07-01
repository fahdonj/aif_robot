pub trait Motor {
    fn power(&mut self, on: bool) -> bool;
    fn set_velocity(&mut self, velocity: i16) -> bool;
    fn reset(&mut self) -> bool;
    fn stop(&mut self,) -> bool; 
}