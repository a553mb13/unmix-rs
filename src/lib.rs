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
pub fn is_fcs(bytes: &[u8]) -> bool {
    bytes.starts_with(b"FCS")
}

/// Parses an 8-byte, space-padded header field into a number.
///
/// FCS headers store each position as text, padded with spaces to fill
/// 8 bytes. For example, `b"      58"` becomes `58`.
///
/// # Errors
///
/// Returns an error if `field` is not valid UTF-8, is blank, or is not a
/// non-negative whole number.
///
/// # Examples
///
/// ```
/// use unmix_rs::parse_offset;
///
/// assert_eq!(parse_offset(b"      58"), Ok(58));
/// assert!(parse_offset(b"     abc").is_err());
/// assert!(parse_offset(b"        ").is_err());
/// ```
pub fn parse_offset(field: &[u8]) -> Result<usize, String> {
    let text = std::str::from_utf8(field).map_err(|e| e.to_string())?;

    let trimmed_text = str::trim(text);

    let num: usize = trimmed_text.parse().map_err(|e| format!("bad value: {e}"))?;
    Ok(num)
}

/// The version and section positions from an FCS file's header.
///
/// Positions are byte offsets from the start of the file. Each end position
/// is the last byte of its section, not one past it.
#[derive(Debug)]
pub struct Header {
    pub version: String,
    pub text_start: usize,
    pub text_end: usize,
    pub data_start: usize,
    pub data_end: usize,
    pub analysis_start: Option<usize>,
    pub analysis_end: Option<usize>,
}

/// Reads the header from the start of an FCS file.
///
/// `bytes` can be the whole file. Only the first 58 bytes are used.
///
/// # Errors
///
/// Returns an error if `bytes` has fewer than 58 bytes, does not start with
/// `FCS`, or has a version or position that can't be read. Blank ANALYSIS
/// positions are allowed and become `None`.
///
/// # Examples
///
/// ```
/// use unmix_rs::parse_header;
///
/// let bytes = b"FCS3.1          58    1000    1001    5000       0       0";
/// let header = parse_header(bytes).unwrap();
///
/// assert_eq!(header.version, "FCS3.1");
/// assert_eq!(header.text_start, 58);
/// assert_eq!(header.analysis_end, Some(0));
///
/// assert!(parse_header(b"FCS3.1").is_err());
/// ```
pub fn parse_header(bytes: &[u8]) -> Result<Header, String> {
    if bytes.len() < 58 {
        return Err(String::from("File size is too small."))
    }

    if !is_fcs(bytes) {
        return Err(String::from("File is not recognized as an FCS file."))
    }

    let version = std::str::from_utf8(&bytes[0..6]).map_err(|e| e.to_string())?.to_string();
    let text_start = parse_offset(&bytes[10..18])?;
    let text_end = parse_offset(&bytes[18..26])?;
    let data_start = parse_offset(&bytes[26..34])?;
    let data_end = parse_offset(&bytes[34..42])?;
    let analysis_start = parse_optional_offset(&bytes[42..50])?;
    let analysis_end = parse_optional_offset(&bytes[50..58])?;

    Ok(Header { version, text_start, text_end, data_start, data_end, analysis_start, analysis_end })
}

/// Parses an 8-byte header field that is allowed to be blank.
///
/// Returns `None` if `field` is all spaces. Otherwise, it works like
/// [`parse_offset`] and returns the number in `Some`.
///
/// # Errors
///
/// Returns an error if `field` is not blank and is not a valid number.
///
/// # Examples
///
/// ```
/// use unmix_rs::parse_optional_offset;
///
/// assert_eq!(parse_optional_offset(b"      58"), Ok(Some(58)));
/// assert_eq!(parse_optional_offset(b"        "), Ok(None));
/// assert!(parse_optional_offset(b"     abc").is_err());
/// ```
pub fn parse_optional_offset(field: &[u8]) -> Result<Option<usize>, String> {
    if field.iter().all(|byte| *byte == b' ') {
        return Ok(None);
    }

    let offset = parse_offset(field)?;

    Ok(Some(offset))
}