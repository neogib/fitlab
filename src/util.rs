use geographiclib::Geodesic;

use crate::models::activity::Position;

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
