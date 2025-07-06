use crate::controller::Controller;

pub trait Dispatcher
{
    fn dispatch<C: Controller>(&mut self, message: &str, controller: &mut C) -> bool;
}