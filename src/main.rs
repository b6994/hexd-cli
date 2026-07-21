use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

use hexd::error::HexError;
use hexd::hexdump::{render, Options, DEFAULT_WIDTH};

const USAGE: &str = "usage: hexd <file> [--width N] [--limit N]";

fn parse_args<I>(args: I) -> Result<(String, Options), HexError>
where
    I: Iterator<Item = String>,
{
    let mut args = args;
    let mut path: Option<String> = None;
    let mut width = DEFAULT_WIDTH;
    let mut limit: Option<usize> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--width" | "-w" => {
                let raw = args.next().ok_or(HexError::MissingValue("--width"))?;
                width = raw
                    .parse::<usize>()
                    .map_err(|_| HexError::InvalidNumber { flag: "--width", raw })?;
            }
            "--limit" | "-n" => {
                let raw = args.next().ok_or(HexError::MissingValue("--limit"))?;
                limit = Some(
                    raw.parse::<usize>()
                        .map_err(|_| HexError::InvalidNumber { flag: "--limit", raw })?,
                );
            }
            flag if flag.starts_with('-') && flag.len() > 1 => {
                return Err(HexError::UnknownFlag(flag.to_string()))
            }
            name => {
                if path.is_some() {
                    return Err(HexError::TooManyInputs(name.to_string()));
                }
                path = Some(name.to_string());
            }
        }
    }

    let path = path.ok_or(HexError::MissingPath)?;
    let options = Options::new(width, limit)?;
    Ok((path, options))
}

fn run<I>(args: I) -> Result<(), HexError>
where
    I: Iterator<Item = String>,
{
    let (path, options) = parse_args(args)?;
    let bytes = fs::read(&path).map_err(|source| HexError::Open { path: path.clone(), source })?;
    let text = render(&bytes, options);
    let stdout = io::stdout();
    let mut out = stdout.lock();
    out.write_all(text.as_bytes())?;
    Ok(())
}

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("hexd: {error}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
