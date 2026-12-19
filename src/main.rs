use std::{env, fs, process::exit};
use unmix_rs::{is_fcs, parse_header};

fn main() {
    let args: Vec<String> = env::args().collect(); // Getting command line args

    if args.len() == 1 {
        eprintln!("Error: Could not find argument.\nUsage: unmix-rs <file.fcs>");
        exit(1)
    }
    let file_path = &args[1]; // Saving value

    // Reading the file and counting how many bytes are contained.
    let bytes = fs::read(file_path).unwrap();
    let bytes_count = bytes.len();

    println!("Searching {file_path}");
    println!("File {file_path} contains {bytes_count} bytes.");

    // Check for the FCS file signature
    if !is_fcs(&bytes) {
        eprintln!("The provided file is not recognized as an FCS file. Please use a valid file.");
        exit(1);
    }
    println!("FCS file detected.");

    // Parse the header
    match parse_header(&bytes) {
        Ok(header) => {
            println!("{:?}", header);
        },
        Err(message) => {
            eprintln!("Failed: {message}");
            exit(1);
        },
    }
}
