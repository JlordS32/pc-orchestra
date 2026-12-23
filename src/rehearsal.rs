use crate::activity::{Activity, App};

struct Part {
    name: &'static str,
    from: f64,
    to: f64,
    bytes_per_second: f64,
}

const LENGTH: f64 = 60.0;

const PARTS: [Part; 6] = [
    Part { name: "Spotify", from: 5.0, to: 60.0, bytes_per_second: 40_000.0 },
    Part { name: "Google Chrome", from: 11.0, to: 52.0, bytes_per_second: 900_000.0 },
    Part { name: "Discord", from: 17.0, to: 56.0, bytes_per_second: 15_000.0 },
    Part { name: "Steam", from: 25.0, to: 46.0, bytes_per_second: 18_000_000.0 },
    Part { name: "OneDrive", from: 30.0, to: 44.0, bytes_per_second: 2_500_000.0 },
    Part { name: "Visual Studio Code", from: 34.0, to: 50.0, bytes_per_second: 120_000.0 },
];

fn ramp(time: f64, points: &[(f64, f64)]) -> f64 {
    for pair in points.windows(2) {
        let ((start, from), (end, to)) = (pair[0], pair[1]);
        if time < end {
            return from + (to - from) * ((time - start) / (end - start)).clamp(0.0, 1.0);
        }
    }
    points.last().map_or(0.0, |point| point.1)
}

pub fn activity_at(seconds: f64) -> Activity {
    let time = seconds % LENGTH;
    let apps = PARTS
        .iter()
        .filter(|part| (part.from..part.to).contains(&time))
        .map(|part| App { name: part.name.to_string(), bytes_per_second: part.bytes_per_second })
        .collect();
    let processor =
        [(0.0, 0.03), (10.0, 0.08), (18.0, 0.2), (26.0, 0.45), (34.0, 0.95), (44.0, 0.9), (50.0, 0.3), (60.0, 0.03)];
    let disk = [
        (0.0, 0.0),
        (7.0, 0.0),
        (9.0, 400_000.0),
        (24.0, 4_000_000.0),
        (28.0, 2e8),
        (44.0, 2e8),
        (54.0, 200_000.0),
        (60.0, 0.0),
    ];
    let memory = [(0.0, 0.35), (20.0, 0.5), (40.0, 0.88), (52.0, 0.6), (60.0, 0.35)];
    Activity {
        memory: ramp(time, &memory),
        processor: ramp(time, &processor),
        disk_bytes_per_second: ramp(time, &disk),
        apps,
    }
}
