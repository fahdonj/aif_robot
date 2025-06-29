pub trait SerialPublisher {
    fn publish(&mut self, message: &str);
}