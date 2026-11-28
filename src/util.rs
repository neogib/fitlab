use chrono::Utc;
use geographiclib::Geodesic;
use rustyfit::profile::typedef;

use crate::models::activity::{ActivityError, Position};

const EARTH_RADIUS_METERS: f64 = 6_371_000.0;

pub trait Invalid: PartialEq + Sized {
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

pub fn valid<T: Invalid>(value: T) -> Option<T> {
    (!value.is_invalid()).then_some(value)
}

pub fn haversine_distance_between(pos1: &Position, pos2: &Position) -> f64 {
    let (lat1_rad, lon1_rad) = pos1.radians();
    let (lat2_rad, lon2_rad) = pos2.radians();

    let dlat = lat2_rad - lat1_rad;
    let dlon = lon2_rad - lon1_rad;

    let a =
        (dlat / 2.0).sin().powi(2) + lat1_rad.cos() * lat2_rad.cos() * (dlon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    EARTH_RADIUS_METERS * c
}

pub fn geodesic_distance_meters(pos1: &Position, pos2: &Position) -> f64 {
    let g = Geodesic::wgs84();
    let result = g.inverse(
        pos1.latitude(),
        pos1.longitude(),
        pos2.latitude(),
        pos2.longitude(),
    );
    result.1 // distance in meters
}

pub fn total_value(value: u16, fractional: Option<f64>) -> Option<f64> {
    (value != u16::MAX).then_some(f64::from(value) + fractional.unwrap_or(0.0))
}

pub fn format_duration(duration: chrono::Duration) -> String {
    let seconds = duration.num_seconds();
    format!(
        "{}:{:02}:{:02}",
        seconds / 3600,
        (seconds / 60) % 60,
        seconds % 60
    )
}

pub fn format_lap_duration(duration: chrono::Duration) -> String {
    let seconds = duration.num_seconds();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

pub fn mps_to_kmh(v: f64) -> f64 {
    v * 3.6
}

pub fn m_to_km(d: f64) -> f64 {
    d / 1000.0
}

pub fn fit_to_utc(ts: typedef::DateTime) -> Result<chrono::DateTime<Utc>, ActivityError> {
    ts.unix_timestamp()
        .and_then(chrono::DateTime::from_timestamp_secs)
        .ok_or(ActivityError::MissingField("timestamp"))
}
