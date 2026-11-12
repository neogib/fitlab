use embedded_io_adapters::std::FromStd;
use rustyfit::{
    Decoder,
    profile::{mesgdef, typedef},
    proto::Value,
};
use std::{error::Error, fs::File, io::BufReader};

pub mod models;
use crate::models::file_info::FileInfo;

pub fn inspect(file_path: String) -> Result<(), Box<dyn Error>> {
    let f = File::open(&file_path)?;
    let br = BufReader::new(f);
    let mut reader = FromStd::new(br);

    let mut dec = Decoder::new();

    let Some(fit) = dec.decode(&mut reader)? else {
        return Ok(()); // reader is empty from the start, skip.
    };

    println!("file_header's data_size: {}", fit.file_header.data_size);
    println!("messages count: {}", fit.messages.len());
    for mesg in &fit.messages {
        match mesg.num {
            typedef::MesgNum::FILE_ID => {
                let file_id = mesgdef::FileId::from(mesg);
                let file_info = FileInfo::build(&file_id, &file_path)?;
                println!("{file_info}");
            }
            // typedef::MesgNum::SESSION => {
            //     // But it's more convenience to convert mesg into mesgdef's struct.
            //     let ses = mesgdef::Session::from(mesg);
            //     println!(
            //         "session:\n start_time: {:?}\n sport: {}\n num_laps: {}",
            //         ses.start_time.unix_timestamp(),
            //         ses.sport,
            //         ses.num_laps
            //     );
            // }
            _ => {}
        }
    }

    Ok(())
}
