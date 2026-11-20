use thiserror::Error;

use crate::util::valid;

use super::file_info::FileInfo;
use chrono::{DateTime, Duration, Utc};
use rustyfit::{
    profile::{mesgdef, typedef},
    semconv::to_degrees,
};

#[derive(Error, Debug, PartialEq)]
pub enum ActivityError {
    #[error("missing or invalid required field: {0}")]
    MissingField(&'static str),
}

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

struct Summary {
    sport: typedef::Sport,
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

macro_rules! impl_summary_try_from {
    ($($t:ty),+) => {
        $(
            impl TryFrom<&$t> for Summary {
                type Error = ActivityError;

                fn try_from(source: &$t) -> Result<Self, Self::Error> {
                    let start_time = source
                        .start_time
                        .unix_timestamp()
                        .and_then(DateTime::<Utc>::from_timestamp_secs)
                        .ok_or(ActivityError::MissingField("start_time"))?;

                    let elapsed_time = Duration::seconds(
                        source
                            .total_elapsed_time_scaled()
                            .ok_or(ActivityError::MissingField("total_elapsed_time"))?
                            .round() as i64,
                    );

                    Ok(Summary {
                        sport: source.sport,
                        start_time,
                        elapsed_time,
                        timer_time: source
                            .total_timer_time_scaled()
                            .map(|value| Duration::seconds(value.round() as i64)),
                        distance: source.total_distance_scaled().map(m_to_km),
                        avg_heart_rate: valid(source.avg_heart_rate),
                        max_heart_rate: valid(source.max_heart_rate),
                        min_heart_rate: valid(source.min_heart_rate),
                        ascent: total_value(
                            source.total_ascent,
                            source.total_fractional_ascent_scaled(),
                        ),
                        descent: total_value(
                            source.total_descent,
                            source.total_fractional_descent_scaled(),
                        ),
                        avg_speed: source
                            .enhanced_avg_speed_scaled()
                            .or_else(|| source.avg_speed_scaled()),
                        max_speed: source
                            .enhanced_max_speed_scaled()
                            .or_else(|| source.max_speed_scaled()),
                        calories: valid(source.total_calories),
                        start_position: position(source.start_position_lat, source.start_position_long),
                    })
                }
            }
        )+
    };
}

impl_summary_try_from!(mesgdef::Session, mesgdef::Lap);

pub struct Lap {
    summary: Summary,
    end_position: Option<Position>,
    trigger: Option<String>,
}

impl TryFrom<&mesgdef::Lap> for Lap {
    type Error = ActivityError;

    fn try_from(lap: &mesgdef::Lap) -> Result<Self, Self::Error> {
        Ok(Lap {
            summary: Summary::try_from(lap)?,
            end_position: position(lap.end_position_lat, lap.end_position_long),
            trigger: None,
        })
    }
}
impl Lap {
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

impl TryFrom<&mesgdef::Session> for Session {
    type Error = ActivityError;

    fn try_from(session: &mesgdef::Session) -> Result<Self, Self::Error> {
        Ok(Session {
            summary: Summary::try_from(session)?,
            num_laps: valid(session.num_laps),
        })
    }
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
        writeln!(f, "  sport           {}", self.summary.sport)?;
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
