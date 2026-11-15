use super::file_info::FileInfo;
use chrono::{DateTime, Duration, Utc};
use rustyfit::{
    profile::{mesgdef, typedef},
    semconv::to_degrees,
};

fn mps_to_kmh(v: f64) -> f64 {
    v * 3.6
}

fn m_to_km(d: f64) -> f64 {
    d / 1000.0
}

pub struct Activity {
    file: FileInfo,
    sessions: Vec<Session>,
    laps: Vec<Lap>,
    samples: Vec<Sample>,
}

#[derive(Debug, Clone, Copy)]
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

    elapsed_time: Duration,
    timer_time: Option<Duration>,

    distance: Option<f64>,

    avg_heart_rate: Option<u8>,
    max_heart_rate: Option<u8>,
    min_heart_rate: Option<u8>,

    ascent: Option<f64>,
    descent: Option<f64>,

    avg_speed: Option<f64>,
    max_speed: Option<f64>,

    calories: Option<u16>,

    start_position: Option<Position>,
}

pub struct Lap {
    summary: Summary,
    end_position: Option<Position>,
    trigger: Option<String>,
}

impl Lap {
    pub fn build(lap: &mesgdef::Lap) -> Result<Self, Box<dyn std::error::Error>> {
        let sport = match lap.sport {
            typedef::Sport::RUNNING => Sport::Running,
            typedef::Sport::CYCLING => Sport::Cycling,
            typedef::Sport::SWIMMING => Sport::Swimming,
            typedef::Sport::WALKING => Sport::Walking,
            _ => Sport::Other(format!("{:?}", lap.sport)),
        };
        let start_time = lap
            .start_time
            .unix_timestamp()
            .and_then(DateTime::<Utc>::from_timestamp_secs)
            .ok_or("missing or invalid lap start_time")?;
        let summary = Summary {
            sport,
            start_time,
            elapsed_time: Duration::seconds(
                lap.total_elapsed_time_scaled()
                    .ok_or("missing or invalid lap elapsed time")?
                    .round() as i64,
            ),
            timer_time: lap
                .total_timer_time_scaled()
                .map(|value| Duration::seconds(value.round() as i64)),
            distance: lap.total_distance_scaled().map(|value| value / 1000.0),
            avg_heart_rate: valid(lap.avg_heart_rate),
            max_heart_rate: valid(lap.max_heart_rate),
            min_heart_rate: valid(lap.min_heart_rate),
            ascent: total_value(lap.total_ascent, lap.total_fractional_ascent_scaled()),
            descent: total_value(lap.total_descent, lap.total_fractional_descent_scaled()),
            avg_speed: lap
                .enhanced_avg_speed_scaled()
                .or_else(|| lap.avg_speed_scaled()),
            max_speed: lap
                .enhanced_max_speed_scaled()
                .or_else(|| lap.max_speed_scaled()),
            calories: valid(lap.total_calories),
            start_position: position(lap.start_position_lat, lap.start_position_long),
        };
        Ok(Self {
            summary,
            end_position: position(lap.end_position_lat, lap.end_position_long),
            trigger: None,
        })
    }

    pub fn print_row(&self, number: usize) {
        println!(
            "  {number:<3} {:<8} {:<10} {:<11} {:<8} {:<8} {}",
            format_lap_duration(self.summary.elapsed_time),
            self.summary
                .distance
                .map(|value| format!("{value:.2} km"))
                .unwrap_or_else(|| "-".to_string()),
            self.summary
                .avg_speed
                .map(mps_to_kmh)
                .map_or_else(|| "-".to_string(), |value| format!("{value:.1} km/h")),
            self.summary
                .avg_heart_rate
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string()),
            self.summary
                .max_heart_rate
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string()),
            self.summary
                .ascent
                .map(|value| format!("{value:.0} m"))
                .unwrap_or_else(|| "-".to_string()),
        );
    }
}

pub struct Session {
    summary: Summary,
    num_laps: Option<u16>,
}

impl Session {
    fn new(summary: Summary, num_laps: Option<u16>) -> Self {
        Session { summary, num_laps }
    }

    pub fn build(session: &mesgdef::Session) -> Result<Self, Box<dyn std::error::Error>> {
        let sport = match session.sport {
            typedef::Sport::RUNNING => Sport::Running,
            typedef::Sport::CYCLING => Sport::Cycling,
            typedef::Sport::SWIMMING => Sport::Swimming,
            typedef::Sport::WALKING => Sport::Walking,
            _ => Sport::Other(format!("{:?}", session.sport)),
        };

        let start_time = session
            .start_time
            .unix_timestamp()
            .and_then(DateTime::<Utc>::from_timestamp_secs)
            .ok_or_else(|| "Missing or invalid required field: start_time".to_string())?;

        let summary = Summary {
            sport,
            start_time,
            elapsed_time: Duration::seconds(
                session
                    .total_elapsed_time_scaled()
                    .ok_or("missing or invalid session elapsed time")?
                    .round() as i64,
            ),
            timer_time: session
                .total_timer_time_scaled()
                .map(|value| Duration::seconds(value.round() as i64)),
            distance: session.total_distance_scaled().map(|value| value / 1000.0),
            avg_heart_rate: valid(session.avg_heart_rate),
            max_heart_rate: valid(session.max_heart_rate),
            min_heart_rate: valid(session.min_heart_rate),
            ascent: total_value(
                session.total_ascent,
                session.total_fractional_ascent_scaled(),
            ),
            descent: total_value(
                session.total_descent,
                session.total_fractional_descent_scaled(),
            ),
            avg_speed: session
                .enhanced_avg_speed_scaled()
                .or_else(|| session.avg_speed_scaled()),
            max_speed: session
                .enhanced_max_speed_scaled()
                .or_else(|| session.max_speed_scaled()),
            calories: valid(session.total_calories),
            start_position: position(session.start_position_lat, session.start_position_long),
        };

        Ok(Session {
            summary,
            num_laps: Some(session.num_laps),
        })
    }
}

trait Invalid: PartialEq + Sized {
    const INVALID: Self;

    fn is_invalid(&self) -> bool {
        *self == Self::INVALID
    }
}

macro_rules! impl_invalid {
    ($($t:ty),+) => {
        $(impl Invalid for $t {
            const INVALID: Self = <$t>::MAX;
        })+
    };
}

impl_invalid!(u8, u16, u32, i8, i16, i32);

fn valid<T: Invalid>(value: T) -> Option<T> {
    (!value.is_invalid()).then_some(value)
}

fn position(latitude: i32, longitude: i32) -> Option<Position> {
    let lat = to_degrees(latitude);
    let lon = to_degrees(longitude);
    if lat.is_none() || lon.is_none() {
        return None;
    }
    Some(Position {
        latitude: lat.unwrap(),
        longitude: lon.unwrap(),
    })
}

fn total_value(value: u16, fractional: Option<f64>) -> Option<f64> {
    (value != u16::MAX).then_some(f64::from(value) + fractional.unwrap_or(0.0))
}

fn format_duration(duration: Duration) -> String {
    let seconds = duration.num_seconds();
    format!(
        "{}:{:02}:{:02}",
        seconds / 3600,
        (seconds / 60) % 60,
        seconds % 60
    )
}

fn format_lap_duration(duration: Duration) -> String {
    let seconds = duration.num_seconds();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

impl std::fmt::Display for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Session")?;
        writeln!(f, "────────────────────────────────────────")?;
        writeln!(
            f,
            "  sport           {}",
            match &self.summary.sport {
                Sport::Running => "running",
                Sport::Cycling => "cycling",
                Sport::Swimming => "swimming",
                Sport::Walking => "walking",
                Sport::Other(value) => value.as_str(),
            }
        )?;
        writeln!(
            f,
            "  start           {}",
            self.summary.start_time.format("%Y-%m-%d %H:%M:%S")
        )?;
        writeln!(
            f,
            "  elapsed time    {}",
            format_duration(self.summary.elapsed_time)
        )?;
        if let Some(timer_time) = self.summary.timer_time {
            writeln!(f, "  timer time      {}", format_duration(timer_time))?;
        }
        if let Some(distance) = self.summary.distance {
            writeln!(f, "  distance        {:.2} km", distance)?;
        }
        if let Some(avg_speed) = self.summary.avg_speed {
            writeln!(f, "  avg speed       {:.1} km/h", mps_to_kmh(avg_speed))?;
        }
        if let Some(max_speed) = self.summary.max_speed {
            writeln!(f, "  max speed       {:.1} km/h", mps_to_kmh(max_speed))?;
        }
        if let Some(avg_hr) = self.summary.avg_heart_rate {
            writeln!(f, "  avg HR          {avg_hr} bpm")?;
        }
        if let Some(max_hr) = self.summary.max_heart_rate {
            writeln!(f, "  max HR          {max_hr} bpm")?;
        }
        if let Some(ascent) = self.summary.ascent {
            writeln!(f, "  ascent          {:.0} m", ascent)?;
        }
        if let Some(descent) = self.summary.descent {
            writeln!(f, "  descent         {:.0} m", descent)?;
        }
        Ok(())
    }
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
