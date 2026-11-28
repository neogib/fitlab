use std::{error::Error, process};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {}", err);
        process::exit(1);
    });

    match config.command.as_str() {
        "inspect" => fitlab::inspect(config.file_path)?,
        "distance" => fitlab::distance(config.file_path)?,
        "segment" => {
            let config_path = "segments.toml";
            fitlab::segment(config.file_path, config_path)?;
        }

        _ => {
            println!("Unknown command: {}", config.command);
        }
    }
    Ok(())
}

struct Config {
    command: String,
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }
        let command = args[1].clone();
        let file_path = args[2].clone();
        Ok(Config { command, file_path })
    }
}
