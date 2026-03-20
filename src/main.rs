use std::{env, fs::File, io::{BufRead, BufReader}};
use minigrep::*;

fn printvec(vec: &Vec<String>) {
    for entry in vec {
        println!("{}", entry);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    dbg!(&args);

    if args.len() < 3 {
        eprintln!("Usage: {} <query> <file>", args[0]);
        std::process::exit(1);
    }

    if args.iter().any(|a| a == "--help") {
        println!("Usage: [-i] [-n] [-v] [-c] <query> <file 1> <file 2>...");
        std::process::exit(0);
    }

    let config = parse_args(&args)?;

    for file_path in &config.file_path {
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        let contents = reader.lines().collect::<Result<Vec<String>, _>>()?;
        let result = search(&config, &contents);

        if config.count_only {
            println!("File: {}, {}", file_path, result.len());
            continue;
        }

        if result.len() == 0 {
            println!("Couldnt find entry in file: {}", file_path)
        } else {
            println!("File: {}", file_path);
            printvec(&result);
        }
    }

    Ok(())
}