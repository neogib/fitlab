use super::file_info::FileInfo;
use chrono::{DateTime, Duration, Utc};

pub struct Activity {
    file: FileInfo,
    sessions: Vec<Session>,
    laps: Vec<Lap>,
    samples: Vec<Sample>,
}

struct Position {
    latitude: f64,
    longitude: f64,
}

enum Sport {
    Running,
    Cycling,
    Swimming,
    Walking,
    Other(String),
}

struct Summary {
    sport: Sport,
    start_time: DateTime<Utc>,
    end_time: DateTime<Utc>,

    elapsed_time: Duration,
    timer_time: Option<Duration>,

    distance: Option<f64>,

    avg_heart_rate: Option<u8>,
    max_heart_rate: Option<u8>,
    min_heart_rate: Option<u8>,

    ascent: Option<u16>,
    descent: Option<u16>,

    avg_speed: Option<f64>,
    max_speed: Option<f64>,

    calories: Option<u16>,

    start_position: Option<Position>,
}

struct Lap {
    summary: Summary,
    end_position: Option<Position>,
    trigger: Option<String>,
}

struct Session {
    summary: Summary,
    num_laps: Option<u16>,
}

struct Sample {
    timestamp: DateTime<Utc>,

    position: Option<Position>,
    distance: Option<f64>,

    heart_rate: Option<u8>,
    speed: Option<f64>,
    altitude: Option<f64>,
    temperature: Option<i8>,
}
