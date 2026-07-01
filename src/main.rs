use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use nonce_tracker::{load_records, nonce_gaps, AppError};

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), AppError> {
    let cli = parse_args(args)?;
    let records = load_records(&cli.path)?;
    let gaps = nonce_gaps(&records, &cli.address)?;
    if gaps.is_empty() {
        println!("{}: no gaps", cli.address);
        return Ok(());
    }
    for (start, end) in gaps {
        if start == end {
            println!("{}: missing {}", cli.address, start);
        } else {
            println!("{}: missing {}-{}", cli.address, start, end);
        }
    }
    Ok(())
}

struct Cli {
    path: PathBuf,
    address: String,
}

fn parse_args(args: Vec<String>) -> Result<Cli, AppError> {
    if args.len() < 3 {
        return Err(AppError::Usage(
            "usage: nonces <txs.jsonl> --address <0x...>".to_string(),
        ));
    }
    let path = PathBuf::from(&args[0]);
    let mut address = None;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--address" => {
                index += 1;
                if index >= args.len() {
                    return Err(AppError::Usage("--address requires a value".to_string()));
                }
                address = Some(args[index].clone());
            }
            other => {
                return Err(AppError::Usage(format!("unknown argument: {other}")));
            }
        }
        index += 1;
    }
    let address = address.ok_or_else(|| AppError::Usage("--address is required".to_string()))?;
    if !address.starts_with("0x") {
        return Err(AppError::Usage("address must start with 0x".to_string()));
    }
    Ok(Cli { path, address })
}
