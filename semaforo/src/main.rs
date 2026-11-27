mod traffic;
use traffic::TrafficLight;

fn main() {
    let red = TrafficLight::Red(30);
    let yellow = TrafficLight::Yellow(5);
    let green = TrafficLight::Green(25);
    println!("{}", red.status());
    println!("{}", yellow.status());
    println!("{}", green.status());
}
