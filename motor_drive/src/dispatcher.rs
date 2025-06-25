pub trait Dispatcher {
    fn dispatch(&self, message: &str);
}