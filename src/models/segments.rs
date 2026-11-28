use core::fmt;
use std::path::PathBuf;

use chrono::{DateTime, Local, Utc};
use serde::Deserialize;
use thiserror::Error;

use crate::models::activity::{ActivityError, Position};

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
    pub avg_heart_rate: Option<u8>,
    pub max_heart_rate: Option<u8>,
}

impl fmt::Display for CompletedSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} (time: {}, avg speed: {:.2} m/s, avg HR: {:.1?}, max HR: {:.1?})",
            self.name,
            self.start.with_timezone(&Local),
            self.time,
            self.avg_speed,
            self.avg_heart_rate,
            self.max_heart_rate
        )
    }
}
