use std::{
    collections::BTreeMap,
    fmt::{self, Display},
    io,
    path::Path,
};

use chrono::{DateTime, Duration, Local, Utc};
use embedded_io_adapters::std::FromStd;
use rustyfit::{
    Decoder,
    profile::{
        mesgdef,
        typedef::{self},
    },
    semconv::to_degrees,
};
use serde::Deserialize;
use std::{fs::File, io::BufReader};
use thiserror::Error;

use crate::{
    models::file_info::{FileInfo, FileInfoError},
    util::valid,
};

#[derive(Error, Debug)]
pub enum ActivityError {
    #[error("missing or invalid required field: {0}")]
    MissingField(&'static str),

    #[error("I/O error")]
    Io(#[from] std::io::Error),

    #[error("FIT decoding error")]
    FitDecoding(#[from] rustyfit::DecoderError<io::Error>),

    #[error("Empty FIT file")]
    EmptyFitFile,

    #[error("file info error")]
    FileInfo(#[from] FileInfoError),
}

#[derive(Debug)]
pub struct Activity {
    file: FileInfo,
    sessions: Vec<Session>,
    laps: Vec<Lap>,
    records: Vec<Record>,
    events: Vec<mesgdef::Event>,
}

impl Activity {
    pub fn from_file<P: AsRef<Path>>(file_path: P) -> Result<Self, ActivityError> {
        let path = file_path.as_ref();
        let f = File::open(path)?;
        let br = BufReader::new(f);
        let mut reader = FromStd::new(br);

        let mut dec = Decoder::new();

        let Some(fit) = dec.decode(&mut reader)? else {
            return Err(ActivityError::EmptyFitFile);
        };

        let mut file_info = None;
        let mut sessions = Vec::new();
        let mut laps = Vec::new();
        let mut records = Vec::new();
        let mut message_counts: BTreeMap<u16, usize> = BTreeMap::new();
        let mut events = Vec::new();

        for mesg in &fit.messages {
            *message_counts.entry(mesg.num.0).or_default() += 1;
            match mesg.num {
                typedef::MesgNum::FILE_ID => {
                    let file_id = mesgdef::FileId::from(mesg);
                    file_info = Some(FileInfo::build(&file_id, path)?);
                }
                typedef::MesgNum::SESSION => {
                    sessions.push(Session::try_from(&mesgdef::Session::from(mesg))?);
                }
                typedef::MesgNum::LAP => {
                    laps.push(Lap::try_from(&mesgdef::Lap::from(mesg))?);
                }
                typedef::MesgNum::RECORD => {
                    records.push(Record::try_from(&mesgdef::Record::from(mesg))?);
                }
                typedef::MesgNum::EVENT => {
                    events.push(mesgdef::Event::from(mesg));
                }
                _ => {}
            }
        }

        let mut file_info = file_info.ok_or(ActivityError::MissingField("file_id"))?;
        file_info.set_message_counts(message_counts);

        Ok(Activity {
            file: file_info,
            sessions,
            laps,
            records,
            events,
        })
    }

    pub fn records(&self) -> &[Record] {
        &self.records
    }

    pub fn events(&self) -> &[mesgdef::Event] {
        &self.events
    }
}

impl fmt::Display for Activity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.file)?;
        for session in &self.sessions {
            writeln!(f, "{}", session)?;
        }
        print_laps_table(&self.laps);
        Ok(())
    }
}

#[derive(Debug)]
pub struct Session {
    summary: Summary,
    num_laps: Option<u16>,
}

impl TryFrom<&mesgdef::Session> for Session {
    type Error = ActivityError;

    fn try_from(session: &mesgdef::Session) -> Result<Self, Self::Error> {
        Ok(Session {
            summary: Summary::try_from(session)?,
            num_laps: valid(session.num_laps),
        })
    }
}

impl Display for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Session")?;
        writeln!(f, "────────────────────────────────────────")?;
        writeln!(f, "  sport           {}", self.summary.sport)?;
        writeln!(
            f,
            "  start           {}",
            self.summary
                .start_time
                .with_timezone(&Local)
                .format("%Y-%m-%d %H:%M:%S")
        )?;
        writeln!(
            f,
            "  elapsed time    {}",
            format_duration(self.summary.elapsed_time)
        )?;
        if let Some(timer_time) = self.summary.timer_time {
            writeln!(f, "  timer time      {}", format_duration(timer_time))?;
        }
        if let Some(distance) = self.summary.distance {
            writeln!(f, "  distance        {:.2} km", m_to_km(distance))?;
        }
        if let Some(avg_speed) = self.summary.avg_speed {
            writeln!(f, "  avg speed       {:.1} km/h", mps_to_kmh(avg_speed))?;
        }
        if let Some(max_speed) = self.summary.max_speed {
            writeln!(f, "  max speed       {:.1} km/h", mps_to_kmh(max_speed))?;
        }
        if let Some(avg_hr) = self.summary.avg_heart_rate {
            writeln!(f, "  avg HR          {avg_hr} bpm")?;
        }
        if let Some(max_hr) = self.summary.max_heart_rate {
            writeln!(f, "  max HR          {max_hr} bpm")?;
        }
        if let Some(ascent) = self.summary.ascent {
            writeln!(f, "  ascent          {:.0} m", ascent)?;
        }
        if let Some(descent) = self.summary.descent {
            writeln!(f, "  descent         {:.0} m", descent)?;
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct Lap {
    summary: Summary,
    end_position: Option<Position>,
    trigger: Option<String>,
}

impl TryFrom<&mesgdef::Lap> for Lap {
    type Error = ActivityError;

    fn try_from(lap: &mesgdef::Lap) -> Result<Self, Self::Error> {
        Ok(Lap {
            summary: Summary::try_from(lap)?,
            end_position: position(lap.end_position_lat, lap.end_position_long),
            trigger: None,
        })
    }
}

#[derive(Debug)]
pub struct Record {
    timestamp: DateTime<Utc>,

    position: Option<Position>,
    distance: Option<f64>,

    heart_rate: Option<u8>,
    speed: Option<f64>,
    altitude: Option<f64>,
    cadence: Option<u8>,
    power: Option<u16>,
    temperature: Option<i8>,
}

impl Record {
    pub fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    pub fn position(&self) -> Option<Position> {
        self.position
    }

    pub fn distance(&self) -> Option<f64> {
        self.distance
    }

    pub fn heart_rate(&self) -> Option<u8> {
        self.heart_rate
    }

    pub fn speed(&self) -> Option<f64> {
        self.speed
    }

    pub fn altitude(&self) -> Option<f64> {
        self.altitude
    }

    pub fn cadence(&self) -> Option<u8> {
        self.cadence
    }

    pub fn power(&self) -> Option<u16> {
        self.power
    }

    pub fn temperature(&self) -> Option<i8> {
        self.temperature
    }
}

impl TryFrom<&mesgdef::Record> for Record {
    type Error = ActivityError;

    fn try_from(session: &mesgdef::Record) -> Result<Self, Self::Error> {
        Ok(Record {
            timestamp: fit_to_utc(session.timestamp)?,
            position: position(session.position_lat, session.position_long),
            distance: session.distance_scaled(),
            heart_rate: valid(session.heart_rate),
            speed: session
                .enhanced_speed_scaled()
                .or_else(|| session.speed_scaled()),
            altitude: session
                .enhanced_altitude_scaled()
                .or_else(|| session.altitude_scaled()),
            cadence: valid(session.cadence),
            power: valid(session.power),
            temperature: valid(session.temperature),
        })
    }
}

impl Display for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.timestamp.format("%Y-%m-%d %H:%M:%S"))?;
        if let Some(pos) = self.position {
            write!(f, " | pos: {pos}")?;
        }
        if let Some(dist) = self.distance {
            write!(f, " | dist: {dist:.1} m")?;
        }
        if let Some(speed) = self.speed {
            write!(f, " | speed: {:.1} km/h", mps_to_kmh(speed))?;
        }
        if let Some(hr) = self.heart_rate {
            write!(f, " | HR: {hr} bpm")?;
        }
        if let Some(alt) = self.altitude {
            write!(f, " | alt: {alt:.1} m")?;
        }
        if let Some(cadence) = self.cadence {
            write!(f, " | cadence: {cadence} rpm")?;
        }
        if let Some(power) = self.power {
            write!(f, " | power: {power} W")?;
        }
        if let Some(temp) = self.temperature {
            write!(f, " | temp: {temp}°C")?;
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct Summary {
    sport: typedef::Sport,
    start_time: DateTime<Utc>,

    elapsed_time: Duration,
    timer_time: Option<Duration>,

    distance: Option<f64>,

    avg_heart_rate: Option<u8>,
    max_heart_rate: Option<u8>,
    min_heart_rate: Option<u8>,

    ascent: Option<f64>,
    descent: Option<f64>,

    avg_speed: Option<f64>,
    max_speed: Option<f64>,

    calories: Option<u16>,

    start_position: Option<Position>,
}

macro_rules! impl_summary_try_from {
    ($($t:ty),+) => {
        $(
            impl TryFrom<&$t> for Summary {
                type Error = ActivityError;

                fn try_from(source: &$t) -> Result<Self, Self::Error> {
                    let start_time = fit_to_utc(source.start_time)?;
                    let elapsed_time = Duration::seconds(
                        source
                            .total_elapsed_time_scaled()
                            .ok_or(ActivityError::MissingField("total_elapsed_time"))?
                            .round() as i64,
                    );

                    Ok(Summary {
                        sport: source.sport,
                        start_time,
                        elapsed_time,
                        timer_time: source
                            .total_timer_time_scaled()
                            .map(|value| Duration::seconds(value.round() as i64)),
                        distance: source.total_distance_scaled(),
                        avg_heart_rate: valid(source.avg_heart_rate),
                        max_heart_rate: valid(source.max_heart_rate),
                        min_heart_rate: valid(source.min_heart_rate),
                        ascent: total_value(
                            source.total_ascent,
                            source.total_fractional_ascent_scaled(),
                        ),
                        descent: total_value(
                            source.total_descent,
                            source.total_fractional_descent_scaled(),
                        ),
                        avg_speed: source
                            .enhanced_avg_speed_scaled()
                            .or_else(|| source.avg_speed_scaled()),
                        max_speed: source
                            .enhanced_max_speed_scaled()
                            .or_else(|| source.max_speed_scaled()),
                        calories: valid(source.total_calories),
                        start_position: position(source.start_position_lat, source.start_position_long),
                    })
                }
            }
        )+
    };
}

impl_summary_try_from!(mesgdef::Session, mesgdef::Lap);

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Position {
    latitude: f64,
    longitude: f64,
}

impl Position {
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Position {
            latitude,
            longitude,
        }
    }

    pub fn latitude(&self) -> f64 {
        self.latitude
    }

    pub fn longitude(&self) -> f64 {
        self.longitude
    }

    pub fn radians(&self) -> (f64, f64) {
        (self.latitude.to_radians(), self.longitude.to_radians())
    }
}

impl Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:.5}, {:.5})", self.latitude, self.longitude)
    }
}

/// Time spans (in seconds) during which the activity timer was active.
pub struct ActiveIntervals(Vec<(i64, i64)>);

impl ActiveIntervals {
    /// Builds intervals from timer start/stop events.
    pub fn from_events(events: &[mesgdef::Event], last_record_ts: i64) -> Self {
        let mut intervals = Vec::new();
        let mut start: Option<i64> = None;

        for e in events.iter().filter(|e| e.event == typedef::Event::TIMER) {
            let ts = e.timestamp.unix_timestamp().unwrap_or(0);
            if e.event_type == typedef::EventType::START {
                start.get_or_insert(ts);
            } else if is_stop(e.event_type)
                && let Some(s) = start.take()
            {
                intervals.push((s, ts));
            }
        }
        // activity ended without a final stop event
        if let Some(s) = start {
            intervals.push((s, last_record_ts));
        }
        Self(intervals)
    }

    /// True if the whole span [t1, t2] lies inside a single active interval.
    pub fn contains_span(&self, t1: i64, t2: i64) -> bool {
        self.0.iter().any(|&(s, e)| s <= t1 && t2 <= e)
    }

    /// Total active (timer) time in seconds.
    pub fn total_secs(&self) -> i64 {
        self.0.iter().map(|&(s, e)| e - s).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn is_stop(t: typedef::EventType) -> bool {
    t == typedef::EventType::STOP
        || t == typedef::EventType::STOP_ALL
        || t == typedef::EventType::STOP_DISABLE
        || t == typedef::EventType::STOP_DISABLE_ALL
}

fn position(latitude: i32, longitude: i32) -> Option<Position> {
    let lat = to_degrees(latitude);
    let lon = to_degrees(longitude);
    if lat.is_none() || lon.is_none() {
        return None;
    }
    Some(Position::new(lat.unwrap(), lon.unwrap()))
}

fn total_value(value: u16, fractional: Option<f64>) -> Option<f64> {
    (value != u16::MAX).then_some(f64::from(value) + fractional.unwrap_or(0.0))
}

fn format_duration(duration: Duration) -> String {
    let seconds = duration.num_seconds();
    format!(
        "{}:{:02}:{:02}",
        seconds / 3600,
        (seconds / 60) % 60,
        seconds % 60
    )
}

fn format_lap_duration(duration: Duration) -> String {
    let seconds = duration.num_seconds();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn mps_to_kmh(v: f64) -> f64 {
    v * 3.6
}

fn m_to_km(d: f64) -> f64 {
    d / 1000.0
}

fn fit_to_utc(ts: typedef::DateTime) -> Result<DateTime<Utc>, ActivityError> {
    ts.unix_timestamp()
        .and_then(DateTime::from_timestamp_secs)
        .ok_or(ActivityError::MissingField("timestamp"))
}

fn print_laps_table(laps: &[Lap]) {
    if laps.is_empty() {
        return;
    }

    println!("\nLaps ({})", laps.len());
    println!("──────────────────────────────────────────────────────────────────");
    println!(
        "  {:<3} {:>8} {:>10} {:>11} {:>8} {:>8} {:>8}",
        "#", "time", "distance", "avg speed", "avg HR", "max HR", "ascent"
    );
    println!("──────────────────────────────────────────────────────────────────");

    for (i, lap) in laps.iter().enumerate() {
        let summary = &lap.summary;
        let dur = format_lap_duration(summary.elapsed_time);
        let dist = summary
            .distance
            .map_or("-".into(), |v| format!("{:.2} km", m_to_km(v)));
        let spd = summary
            .avg_speed
            .map(mps_to_kmh)
            .map_or("-".into(), |v| format!("{v:.1} km/h"));
        let avg_hr = summary.avg_heart_rate.map_or("-".into(), |v| v.to_string());
        let max_hr = summary.max_heart_rate.map_or("-".into(), |v| v.to_string());
        let ascent = summary.ascent.map_or("-".into(), |v| format!("{v:.0} m"));

        println!(
            "  {:<3} {:>8} {:>10} {:>11} {:>8} {:>8} {:>8}",
            i + 1,
            dur,
            dist,
            spd,
            avg_hr,
            max_hr,
            ascent
        );
    }
}
