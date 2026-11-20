use embedded_io_adapters::std::FromStd;
use rustyfit::{
    Decoder,
    profile::{mesgdef, typedef},
};
use std::{error::Error, fs::File, io::BufReader};

pub mod models;
mod util;
use crate::models::{
    activity::{Lap, Session},
    file_info::FileInfo,
};

pub fn inspect(file_path: String) -> Result<(), Box<dyn Error>> {
    let f = File::open(&file_path)?;
    let br = BufReader::new(f);
    let mut reader = FromStd::new(br);

    let mut dec = Decoder::new();

    let Some(fit) = dec.decode(&mut reader)? else {
        return Ok(()); // reader is empty from the start, skip.
    };

    let mut file_info = None;
    let mut session = None;
    let mut laps = Vec::new();

    for mesg in &fit.messages {
        match mesg.num {
            typedef::MesgNum::FILE_ID => {
                let file_id = mesgdef::FileId::from(mesg);
                file_info = Some(FileInfo::build(&file_id, &file_path)?);
            }
            typedef::MesgNum::SESSION => {
                session = Some(Session::try_from(&mesgdef::Session::from(mesg))?);
            }
            typedef::MesgNum::LAP => {
                laps.push(Lap::try_from(&mesgdef::Lap::from(mesg))?);
            }
            _ => {}
        }
    }

    let file_info = file_info.ok_or("FIT file does not contain a file_id message")?;
    let session = session.ok_or("FIT file does not contain a session message")?;
    println!("{file_info}\n{session}");
    println!("Laps ({})", laps.len());
    println!("────────────────────────────────────────");
    println!("  #   time     distance   avg speed   avg HR   max HR   ascent");
    for (number, lap) in laps.iter().enumerate() {
        lap.print_row(number + 1);
    }

    Ok(())
}
