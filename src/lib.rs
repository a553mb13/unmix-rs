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