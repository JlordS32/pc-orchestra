use pc_orchestra::activity::speed_label;
use pc_orchestra::meter::Meter;
use std::time::Duration;

fn main() {
    let seconds = std::env::args().nth(1).map_or(10, |text| text.parse().expect("seconds is a number"));
    let mut meter = Meter::new();
    for _ in 0..seconds {
        std::thread::sleep(Duration::from_secs(1));
        let now = meter.read();
        let apps: Vec<String> =
            now.apps.iter().map(|app| format!("{} {}", app.name, speed_label(app.bytes_per_second))).collect();
        println!(
            "processor {:.0}%, memory {:.0}%, disk {}, apps: {}",
            now.processor * 100.0,
            now.memory * 100.0,
            speed_label(now.disk_bytes_per_second),
            apps.join(", ")
        );
    }
}
