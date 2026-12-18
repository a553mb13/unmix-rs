use std::{env, fs, process::exit};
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

    if !is_fcs(&bytes) {
        eprintln!("The provided file is not recognized as an FCS file. Please use a valid file.");
        exit(1);
    }
    println!("FCS file detected.");
}

/// Returns `true` if `bytes` starts with the `FCS` file signature.
///
/// This only checks the first 3 bytes. It does not check that the rest of
/// the file is valid. Returns `false` if `bytes` has fewer than 3 bytes.
///
/// # Examples
///
/// ```
/// use unmix_rs::is_fcs;
///
/// assert!(is_fcs(b"FCS3.1"));
/// assert!(!is_fcs(b"hello"));
/// assert!(!is_fcs(b"FC"));
/// ```
fn is_fcs(bytes: &[u8]) -> bool {
    bytes.starts_with(b"FCS")
}
