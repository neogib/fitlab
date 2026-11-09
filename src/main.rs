use std::{collections::HashMap, fs::File};
mod models;

use fitparser::{FitDataRecord, profile::MesgNum};

fn main() {
    // println!(
    //     "Parsing FIT files using Profile version: {}",
    //     fitparser::profile::VERSION
    // );
    // let mut fp = File::open("data/Afternoon_Run.fit")?;
    // for data in fitparser::from_reader(&mut fp)? {
    //     println!("----------------------------------------");
    //     println!("Message: {}", data.kind());
    //     for field in data.fields() {
    //         println!("{}: {} {}", field.name(), field.value(), field.units());
    //     }
    //     println!("----------------------------------------");
    // }

    // if let Some(data) = fitparser::from_reader(&mut fp)?.into_iter().next() {
    //     for field in data.fields() {
    //         println!("{}: {}", field.name(), field.value());
    //     }
    // }
    let mut fp = File::open("data/Ride.fit").expect("Failed to open FIT file");
    let records: Vec<FitDataRecord> =
        fitparser::from_reader(&mut fp).expect("Failed to parse FIT file");
    // message_counts(&records)
    example_message_info(&records, MesgNum::Record);
    example_message_info(&records, MesgNum::Session);
    example_message_info(&records, MesgNum::Lap);
}

fn message_counts(records: &[FitDataRecord]) {
    let mut counts = HashMap::new();
    for record in records {
        *counts.entry(record.kind()).or_insert(0) += 1;
    }
    println!("FIT Messages:");
    println!("----------------------------------------");
    for (kind, count) in counts {
        println!("{}: {}", kind, count);
    }
}

fn example_message_info(records: &[FitDataRecord], message: MesgNum) {
    for record in records {
        if record.kind() == message {
            println!("Message: {}", record.kind());
            println!("----------------------------------------");
            println!("Record: {:#?}", record);
            // for field in record.fields() {
            //     println!("{}: {} {}", field.name(), field.value(), field.units());
            // }
            println!("----------------------------------------");
            break;
        }
    }
}
