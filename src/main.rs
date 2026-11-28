use anyhow::{Result, ensure};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    let config = Config::build(&args)?;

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
    fn build(args: &[String]) -> Result<Config> {
        ensure!(
            args.len() >= 3,
            "not enough arguments, expected at least 2, got {}",
            args.len().saturating_sub(1)
        );
        Ok(Config {
            command: args[1].clone(),
            file_path: args[2].clone(),
        })
    }
}
