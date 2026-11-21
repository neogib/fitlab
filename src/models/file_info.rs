use std::{fmt, path::Path};

use chrono::{DateTime, Utc};
use rustyfit::profile::{mesgdef, typedef};
use thiserror::Error;

use crate::util::valid;

#[derive(Error, Debug, PartialEq)]
pub enum FileInfoError {
    #[error("missing or invalid required field: {0}")]
    MissingField(&'static str),
}

#[derive(Debug)]
pub struct FileInfo {
    name: String,
    file_type: String,
    time_created: DateTime<Utc>,
    device: Device,
}

impl FileInfo {
    pub fn new(
        name: String,
        file_type: String,
        time_created: DateTime<Utc>,
        device: Device,
    ) -> Self {
        FileInfo {
            name,
            file_type,
            time_created,
            device,
        }
    }

    pub fn build(file_id: &mesgdef::FileId, file_path: &Path) -> Result<Self, FileInfoError> {
        let name = file_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_else(|| file_path.to_str().unwrap_or("unknown"))
            .to_string();
        let file_type = file_id.r#type.to_string();

        let time_created = file_id
            .time_created
            .unix_timestamp()
            .and_then(DateTime::<Utc>::from_timestamp_secs)
            .ok_or(FileInfoError::MissingField("time_created"))?;

        let device = Device::from(file_id);

        Ok(FileInfo::new(name, file_type, time_created, device))
    }
}

impl fmt::Display for FileInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "File")?;
        writeln!(f, "────────────────────────────────────────")?;
        writeln!(f, "  name            {}", self.name)?;
        writeln!(f, "  type            {}", self.file_type)?;
        writeln!(
            f,
            "  device          {} {}",
            self.device.manufacturer.as_deref().unwrap_or("unknown"),
            self.device.model.as_deref().unwrap_or("")
        )?;
        writeln!(
            f,
            "  created         {}",
            self.time_created.format("%Y-%m-%d %H:%M:%S")
        )?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct Device {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub serial_number: Option<String>,
}

impl From<&mesgdef::FileId> for Device {
    fn from(file_id: &mesgdef::FileId) -> Self {
        let manufacturer = valid(file_id.manufacturer.0)
            .filter(|&v| v != 0)
            .map(|_| file_id.manufacturer.to_string());

        let model = match (file_id.manufacturer, file_id.product) {
            (typedef::Manufacturer::IGPSPORT, 301) => Some("bsc300".to_string()),
            _ => None,
        };

        let serial_number = valid(file_id.serial_number)
            .filter(|&v| v != 0)
            .map(|v| v.to_string());

        Device {
            manufacturer,
            model,
            serial_number,
        }
    }
}
