use std::{env, fs, process::exit};

fn main() {
    let args: Vec<String> = env::args().collect(); // Getting command line args

    if args.len() == 1 {
        eprintln!("Error: Could not find argument.\nUsage: unmix-rs <file.fcs>");
        exit(1)
    }
    let file_path = &args[1]; // Saving value

    let bytes = fs::read(file_path).unwrap();
    let bytes_count = bytes.len();

    println!("Searching {file_path}");
    println!("File {file_path} contains {bytes_count} bytes.");
}
