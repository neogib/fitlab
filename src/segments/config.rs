use std::path::Path;

use serde::Deserialize;

use crate::models::segments::{SegmentDef, SegmentError};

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
