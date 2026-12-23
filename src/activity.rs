#[derive(Clone, Debug, Default, PartialEq)]
pub struct App {
    pub name: String,
    pub bytes_per_second: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Activity {
    pub processor: f64,
    pub memory: f64,
    pub disk_bytes_per_second: f64,
    pub apps: Vec<App>,
}

const QUIET_NETWORK: f64 = 2_000.0;
const LOUD_NETWORK: f64 = 20_000_000.0;
const QUIET_DISK: f64 = 50_000.0;
const LOUD_DISK: f64 = 500_000_000.0;
const EMPTY_MEMORY: f64 = 0.1;

fn loudness(value: f64, quiet: f64, loud: f64) -> f32 {
    if value <= quiet {
        return 0.0;
    }
    ((value / quiet).ln() / (loud / quiet).ln()).min(1.0) as f32
}

pub fn network_loudness(bytes_per_second: f64) -> f32 {
    loudness(bytes_per_second, QUIET_NETWORK, LOUD_NETWORK)
}

pub fn disk_loudness(bytes_per_second: f64) -> f32 {
    loudness(bytes_per_second, QUIET_DISK, LOUD_DISK)
}

pub fn processor_loudness(processor: f64) -> f32 {
    processor.clamp(0.0, 1.0).powf(0.7) as f32
}

pub fn memory_loudness(memory: f64) -> f32 {
    ((memory - EMPTY_MEMORY) / (1.0 - EMPTY_MEMORY)).clamp(0.0, 1.0) as f32
}

pub fn speed_label(bytes_per_second: f64) -> String {
    if bytes_per_second >= 999_500.0 {
        format!("{:.1} MB/s", bytes_per_second / 1_000_000.0)
    } else {
        format!("{:.0} KB/s", bytes_per_second / 1_000.0)
    }
}

pub fn share_traffic(total: f64, activity: &[(String, u64)]) -> Vec<App> {
    let mut apps: Vec<App> = Vec::new();
    let sum: u64 = activity.iter().map(|(_, bytes)| bytes).sum();
    if sum == 0 || total <= 0.0 {
        return apps;
    }
    for (name, bytes) in activity.iter().filter(|(_, bytes)| *bytes > 0) {
        let share = total * *bytes as f64 / sum as f64;
        match apps.iter_mut().find(|app| app.name == *name) {
            Some(app) => app.bytes_per_second += share,
            None => apps.push(App { name: name.clone(), bytes_per_second: share }),
        }
    }
    apps.sort_by(|a, b| b.bytes_per_second.total_cmp(&a.bytes_per_second));
    apps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loudness_runs_from_silent_to_full() {
        assert_eq!(network_loudness(0.0), 0.0);
        assert_eq!(network_loudness(1e12), 1.0);
        assert!(network_loudness(100_000.0) < network_loudness(1_000_000.0));
        assert_eq!(disk_loudness(10_000.0), 0.0);
        assert_eq!(processor_loudness(7.0), 1.0);
    }

    #[test]
    fn traffic_is_split_by_app_and_adds_up() {
        let seen = [("Edge".to_string(), 100), ("Steam".to_string(), 600), ("Edge".to_string(), 100)];
        let apps = share_traffic(4_000.0, &seen);
        assert_eq!(apps[0], App { name: "Steam".to_string(), bytes_per_second: 3_000.0 });
        assert_eq!(apps[1], App { name: "Edge".to_string(), bytes_per_second: 1_000.0 });
    }

    #[test]
    fn no_traffic_means_no_apps() {
        assert!(share_traffic(5_000.0, &[]).is_empty());
        assert!(share_traffic(0.0, &[("Edge".to_string(), 9)]).is_empty());
    }

    #[test]
    fn speeds_read_naturally() {
        assert_eq!(speed_label(12_400.0), "12 KB/s");
        assert_eq!(speed_label(3_240_000.0), "3.2 MB/s");
        assert_eq!(speed_label(999_900.0), "1.0 MB/s");
    }
}
