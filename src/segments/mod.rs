use crate::{
    models::{
        activity,
        segments::{CompletedSegment, SegmentDef},
    },
    util,
};

pub mod config;

pub fn find_segment(segment: &SegmentDef, records: &[activity::Record]) -> Vec<CompletedSegment> {
    let mut completed_segments: Vec<CompletedSegment> = Vec::new();
    let mut start_record: Option<&activity::Record> = None;
    let mut segment_records: Vec<&activity::Record> = Vec::new();
    let mut distance_from_start = 0.0;
    let mut previous_position: Option<activity::Position> = None;
    for record in records {
        let Some(pos) = record.position() else {
            continue;
        };
        if util::geodesic_distance_meters(&pos, &segment.start) < segment.radius_m {
            start_record = Some(record);
            previous_position = Some(pos);
            segment_records.clear();
        } else if let Some(start) = start_record {
            segment_records.push(record);
            distance_from_start +=
                util::geodesic_distance_meters(&previous_position.unwrap(), &pos);
            previous_position = Some(pos);

            if util::geodesic_distance_meters(&pos, &segment.end) < segment.radius_m {
                // segment completed
                let time = record.timestamp() - start.timestamp();
                let avg_speed = distance_from_start / time.num_seconds() as f64;
                // calculate average speed - TODO
                let (sum, count) = segment_records
                    .iter()
                    .filter_map(|r| r.heart_rate())
                    .fold((0_u64, 0_usize), |(sum, count), hr| {
                        (sum + u64::from(hr), count + 1)
                    });

                let avg_heart_rate: Option<u8> = (count > 0).then(|| (sum / count as u64) as u8);
                let max_heart_rate = segment_records.iter().filter_map(|r| r.heart_rate()).max();
                completed_segments.push(CompletedSegment {
                    name: segment.name.clone(),
                    start: start.timestamp(),
                    time,
                    avg_speed,
                    distance: distance_from_start,
                    avg_heart_rate,
                    max_heart_rate,
                });
                previous_position = None;
                start_record = None;
                segment_records.clear();
            }
        }
    }
    completed_segments
}
