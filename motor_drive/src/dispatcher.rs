use crate::array_of_controllers::ArrayOfControllers;

pub trait Dispatcher {
    fn dispatch(&mut self, message: &str, controllers: &mut ArrayOfControllers) -> bool;
}