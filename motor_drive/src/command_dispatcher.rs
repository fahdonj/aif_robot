pub trait CommandDispatcher {
    fn dispatch(&self, message: &str);
}