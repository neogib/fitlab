use std::path::Path;

use crate::models::activity;

pub mod models;
mod util;

pub fn inspect<P: AsRef<Path>>(file_path: P) -> Result<(), activity::ActivityError> {
    let activity = activity::Activity::from_file(&file_path)?;
    println!("{}", activity);
    Ok(())
}
