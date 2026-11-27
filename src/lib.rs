use std::path::Path;

use chrono::Local;
use geographiclib::Geodesic;

use crate::models::activity::{self, ActiveIntervals, Position, Record};

pub mod models;
mod util;

const EARTH_RADIUS_METERS: f64 = 6_371_000.0;

pub fn inspect<P: AsRef<Path>>(file_path: P) -> Result<(), activity::ActivityError> {
    let activity = activity::Activity::from_file(&file_path)?;
    println!("{}", activity);
    display_records_summary(activity.records());
    Ok(())
}

pub fn distance<P: AsRef<Path>>(file_path: P) -> Result<(), activity::ActivityError> {
    let activity = activity::Activity::from_file(&file_path)?;
    let records = activity.records();
    let last_ts = records.last().map(|r| r.timestamp().timestamp()).unwrap();
    let active = ActiveIntervals::from_events(activity.events(), last_ts);
    let use_events = !active.is_empty();

    // calculate distances using three different methods: device-reported, geodesic, and haversine
    let mut geodesic = 0.0;
    let mut device_total = 0.0;
    let mut haversine = 0.0;

    for w in records.windows(2) {
        let (a, b) = (&w[0], &w[1]);

        // device delta doesn't depend on position being present
        let device_delta = match (a.distance(), b.distance()) {
            (Some(d1), Some(d2)) => d2 - d1,
            _ => 0.0,
        };
        device_total += device_delta;
        let stationary = device_delta == 0.0;

        let (Some(p1), Some(p2)) = (a.position(), b.position()) else {
            continue;
        };

        // exclude gaps
        if (use_events
            && active.contains_span(a.timestamp().timestamp(), b.timestamp().timestamp()))
            || (!use_events && !stationary)
        {
            geodesic += geodesic_distance_meters(p1, p2);
            haversine += haversine_distance_between(p1, p2);
        }
    }

    println!("Device (position-indep): {device_total:.1} m");
    println!("Geodesic (position-dep): {geodesic:.1} m");
    println!(
        "Haversine (position-dep): {haversine:.1} m
"
    );
    println!(
        "Last record distance: {:.1} m",
        records.last().and_then(|r| r.distance()).unwrap_or(0.0)
    );
    Ok(())
}

fn haversine_distance_between(pos1: Position, pos2: Position) -> f64 {
    let (lat1_rad, lon1_rad) = pos1.radians();
    let (lat2_rad, lon2_rad) = pos2.radians();

    let dlat = lat2_rad - lat1_rad;
    let dlon = lon2_rad - lon1_rad;

    let a =
        (dlat / 2.0).sin().powi(2) + lat1_rad.cos() * lat2_rad.cos() * (dlon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    EARTH_RADIUS_METERS * c
}

fn geodesic_distance_meters(pos1: Position, pos2: Position) -> f64 {
    let g = Geodesic::wgs84();
    let result = g.inverse(
        pos1.latitude(),
        pos1.longitude(),
        pos2.latitude(),
        pos2.longitude(),
    );
    result.1 // distance in meters
}

fn display_records_summary(records: &[Record]) {
    println!("Records ({})", records.len());
    println!("────────────────────────────────────────");
    if records.is_empty() {
        return;
    }

    // Timestamps statistics
    let first_timestamp = records
        .first()
        .map(|r| r.timestamp().with_timezone(&Local))
        .unwrap();
    let last_timestamp = records
        .last()
        .map(|r| r.timestamp().with_timezone(&Local))
        .unwrap();
    println!("  {:<16}{}", "first", first_timestamp.format("%H:%M:%S"));
    println!("  {:<16}{}", "last", last_timestamp.format("%H:%M:%S"));

    // Intervals statistics
    let mut count_1s = 0;
    let mut count_2s = 0;
    let mut count_gt2s = 0;
    let mut longest_gap = 0;

    for window in records.windows(2) {
        let interval = (window[1].timestamp() - window[0].timestamp()).num_seconds();
        match interval {
            1 => count_1s += 1,
            2 => count_2s += 1,
            n if n > 2 => {
                count_gt2s += 1;
                longest_gap = longest_gap.max(n);
            }
            _ => {}
        }
    }

    let percentage_1s = (count_1s as f64 / records.len() as f64) * 100.0;
    println!(
        "  {:<16}1 s: {:>6}  ({:.1}%)",
        "interval", count_1s, percentage_1s
    );
    println!("  {:16}2 s: {:>6}", "", count_2s);

    let gap_str = if longest_gap >= 3600 {
        format!(
            "{}:{:02}:{:02}",
            longest_gap / 3600,
            (longest_gap % 3600) / 60,
            longest_gap % 60
        )
    } else {
        format!("{}:{:02}", longest_gap / 60, longest_gap % 60)
    };
    println!(
        "  {:16}>2 s:{:>6}  (longest gap {})",
        "", count_gt2s, gap_str
    );

    // Field coverage
    let mut heart_rate_count = 0;
    let mut speed_count = 0;
    let mut altitude_count = 0;
    let mut position_count = 0;
    for record in records {
        if record.heart_rate().is_some() {
            heart_rate_count += 1;
        }
        if record.speed().is_some() {
            speed_count += 1;
        }
        if record.altitude().is_some() {
            altitude_count += 1;
        }
        if record.position().is_some() {
            position_count += 1;
        }
    }

    let fields = [
        ("heart_rate", heart_rate_count),
        ("speed", speed_count),
        ("altitude", altitude_count),
        ("position", position_count),
    ];

    let total = records.len();
    let total_width = total.to_string().len();

    println!();
    println!("  {:<14}{:<16}coverage", "field", "present",);
    for (name, count) in fields {
        let fraction = format!("{:>width$} / {}", count, total, width = total_width);
        let coverage = if count == 0 {
            "   —".to_string()
        } else {
            let pct = (count as f64 / total as f64) * 100.0;
            format!("{:>7.1}%", pct)
        };
        println!("  {:<14}{:<16}{}", name, fraction, coverage);
    }
}
