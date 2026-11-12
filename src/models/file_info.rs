use std::fmt;

use chrono::{DateTime, Utc};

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
}

impl fmt::Display for FileInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "File")?;
        writeln!(f, "----------------------------------------")?;
        writeln!(f, "   name: {}", self.name)?;
        writeln!(f, "   type: {}", self.file_type)?;
        writeln!(
            f,
            "   device: {} {}",
            self.device.manufacturer,
            self.device.model.as_ref().unwrap_or(&String::new())
        )?;
        writeln!(f, "   time_created: {}", self.time_created)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct Device {
    pub manufacturer: String,
    pub model: Option<String>,
    pub serial_number: String,
}
