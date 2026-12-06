mod notification;
use notification::Notification;

fn main() {
    let alert = Notification::Alert("Server Down".to_string());
    let reminder = Notification::Reminder {title: "Meeting".to_string(), minutes: 30};
    let dismiss = Notification::Dismiss;

    println!("{:?}", alert);
    println!("{:?}", reminder);
    println!("{:?}", dismiss);
}
