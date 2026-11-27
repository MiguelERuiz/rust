pub enum TrafficLight {
    Red(u32),
    Yellow(u32),
    Green(u32),
}

impl TrafficLight {
    pub fn status(&self) -> String {
        match self {
            TrafficLight::Red(seconds) => format!("Stop for {seconds} seconds"),
            TrafficLight::Yellow(seconds) => format!("Caution for {seconds} seconds"),
            TrafficLight::Green(seconds) => format!("Go for {seconds} seconds"),
        }
    }
}
