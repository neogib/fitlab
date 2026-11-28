use std::path::{Path, PathBuf};

use serde::Deserialize;
use thiserror::Error;

use crate::models::activity::{ActivityError, Position};

#[derive(Debug, Error)]
pub enum SegmentError {
    #[error("cannot read {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid TOML in {path}: {source}")]
    Toml {
        path: PathBuf,
        #[source]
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

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(rename = "segment", default)]
    pub segments: Vec<SegmentDef>,
}

pub fn load_config<P: AsRef<Path>>(path: P) -> Result<Config, SegmentError> {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path).map_err(|source| SegmentError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    toml::from_str(&text).map_err(|source| SegmentError::Toml {
        path: path.to_path_buf(),
        source,
    })
}
