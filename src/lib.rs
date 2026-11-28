use std::path::Path;

use chrono::Local;

use crate::{
    models::{
        activity::{self, ActiveIntervals, Record},
        segments::SegmentError,
    },
    segments::config::{self},
};

pub mod models;
pub mod segments;
mod util;

pub fn inspect<P: AsRef<Path>>(file_path: P) -> Result<(), activity::ActivityError> {
    let activity = activity::Activity::from_file(&file_path)?;
    println!("{}", activity);
    display_records_summary(activity.records());
    Ok(())
}

pub fn segment<P: AsRef<Path>, Q: AsRef<Path>>(
    file_path: P,
    config_path: Q,
) -> Result<(), SegmentError> {
    let activity = activity::Activity::from_file(&file_path)?;
    let config = config::load_config(&config_path)?;
    let mut counter = 1;

    println!("Segments:");
    for segment_definition in &config.segments {
        let segments = segments::find_segment(segment_definition, activity.records());
        for segment in &segments {
            println!("{counter} {}", segment);
            counter += 1;
        }
        counter += segments.len();
    }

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
            geodesic += util::geodesic_distance_meters(&p1, &p2);
            haversine += util::haversine_distance_between(&p1, &p2);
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
