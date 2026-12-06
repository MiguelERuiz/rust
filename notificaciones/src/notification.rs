#[derive(Debug)]
pub enum Notification {
    Alert(String),
    Reminder{title: String, minutes: u32},
    Dismiss,
}