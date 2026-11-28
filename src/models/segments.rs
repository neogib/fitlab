use core::fmt;
use std::path::PathBuf;

use chrono::{DateTime, Local, Utc};
use serde::Deserialize;
use thiserror::Error;

use crate::{
    models::activity::{ActivityError, Position},
    util,
};

#[derive(Debug, Error)]
pub enum SegmentError {
    #[error("cannot read {path}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("invalid TOML in {path}")]
    Toml {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error(transparent)]
    Activity(#[from] ActivityError),
}

#[derive(Debug, Deserialize)]
pub struct SegmentDef {
    pub name: String,
    pub start: Position,
    pub end: Position,
    pub radius_m: f64,
}

pub struct CompletedSegment {
    pub name: String,
    pub start: DateTime<Utc>,
    pub time: chrono::Duration,
    pub avg_speed: f64,
    pub distance: f64,
    pub avg_heart_rate: Option<u8>,
    pub max_heart_rate: Option<u8>,
}

impl fmt::Display for CompletedSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} (time: {}, avg speed: {:.2} km/h, distance: {:.3} km, avg HR: {}, max HR: {})",
            self.name,
            self.start.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S"),
            util::format_duration(self.time),
            util::mps_to_kmh(self.avg_speed),
            util::m_to_km(self.distance),
            self.avg_heart_rate.unwrap_or(0),
            self.max_heart_rate.unwrap_or(0)
        )
    }
}
