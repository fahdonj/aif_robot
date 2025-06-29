use crate::controller::ArrayOfControllers;

pub trait Dispatcher {
    fn dispatch(&mut self, message: &str, controllers: &mut ArrayOfControllers) -> bool;
}