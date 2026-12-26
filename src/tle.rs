//! Two-line element sets (TLE): the checksum and the parser.
//!
//! The format is the one of Figure 11 and Appendix B of Vallado, Crawford, Hujsak and Kelso,
//! "Revisiting Spacetrack Report #3", AIAA 2006-6753 Rev 3 (address and sha256 in
//! `PROVENANCE.md`; the paper is not kept in the repository; read: direct). The parser
//! allocates nothing and works on `&str` lines of 69 ASCII characters. Angles in the result are
//! in degrees, as in the file; the mean motion is in revolutions per day.

use crate::error::{Error, invalid};

/// The fields of a two-line element set, in the units of the file.
///
/// The derivative fields keep the scaling of the file: `ndot` is the first derivative of the
/// mean motion divided by 2 (rev/day^2) and `nddot` is the second derivative divided by 6
/// (rev/day^3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tle {
    /// Catalog number, 0 to 99999.
    pub satnum: u32,
    /// Classification character (for example `b'U'`).
    pub classification: u8,
    /// International designator: launch year (2 digits), launch number (3) and piece (3), as
    /// 8 ASCII characters, blanks kept.
    pub designator: [u8; 8],
    /// Epoch year as 4 digits. A two-digit year below 57 is 20xx, otherwise 19xx.
    pub epoch_year: u32,
    /// Epoch day of the year with fraction, 1.0 is January 1 at 0 h (UTC, as the paper assumes).
    pub epoch_day: f64,
    /// First derivative of the mean motion over 2, rev/day^2.
    pub ndot: f64,
    /// Second derivative of the mean motion over 6, rev/day^3.
    pub nddot: f64,
    /// SGP4 drag term, 1/(earth radii).
    pub bstar: f64,
    /// Ephemeris type digit (0 for distributed data).
    pub ephemeris_type: u8,
    /// Element set number.
    pub element_number: u32,
    /// Inclination, degrees, 0 to 180.
    pub inclination: f64,
    /// Right ascension of the ascending node, degrees, 0 up to 360.
    pub raan: f64,
    /// Eccentricity, 0 up to 1.
    pub eccentricity: f64,
    /// Argument of perigee, degrees, 0 up to 360.
    pub arg_perigee: f64,
    /// Mean anomaly, degrees, 0 up to 360.
    pub mean_anomaly: f64,
    /// Mean motion, revolutions per day, greater than 0.
    pub mean_motion: f64,
    /// Revolution number at epoch, 0 to 99999.
    pub rev_number: u32,
}

/// Checksum digit of one line: the sum of its digits plus 1 for each minus sign, modulo 10.
/// Use it to test a line or to add the last digit to a line you build.
///
/// Letters, spaces, periods and plus signs count 0. The last character (the stored checksum)
/// is not part of `line`; pass the first 68 characters.
///
/// # Usage
///
/// Pass the first 68 characters of a line. The result is 0 to 9. Non-ASCII bytes count 0.
///
/// # Precision and provenance
///
/// Integer arithmetic. read: direct (AIAA 2006-6753 Rev 3, Appendix B note 8; `spec/tle.yaml`).
///
/// # Errors
///
/// None; the function always returns a digit.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_orbit::tle::tle_checksum("1 -5-"), 8);
/// ```
///
/// # See also
///
/// [`parse_tle`] checks the stored digit with this function.
///
/// # References
///
/// - Vallado et al. (2006), Revisiting Spacetrack Report #3, Appendix B, Figure 11 (layout) and note 8 (checksum), pp. 30-31; role: algorithm; read: direct.
/// - Method: `docs/methods/tle.md#tle_checksum`.
/// - Status: complete.
#[must_use]
pub fn tle_checksum(line: &str) -> u8 {
    let mut sum = 0_u32;
    for b in line.bytes() {
        match b {
            b'0'..=b'9' => sum += u32::from(b - b'0'),
            b'-' => sum += 1,
            _ => {}
        }
    }
    (sum % 10) as u8
}

fn span(line: &[u8], from: usize, to: usize) -> &[u8] {
    line.get(from..to).unwrap_or(&[])
}

fn at(line: &[u8], i: usize) -> u8 {
    line.get(i).copied().unwrap_or(0)
}

fn digits(line: &[u8], from: usize, to: usize, name: &'static str) -> Result<u32, Error> {
    let mut v = 0_u32;
    let mut seen = false;
    for &b in span(line, from, to) {
        match b {
            b'0'..=b'9' => {
                v = v * 10 + u32::from(b - b'0');
                seen = true;
            }
            b' ' if !seen => {}
            _ => return Err(invalid(name, "must be decimal digits")),
        }
    }
    if seen {
        Ok(v)
    } else {
        Err(invalid(name, "must not be empty"))
    }
}

fn decimal(line: &[u8], from: usize, to: usize, name: &'static str) -> Result<f64, Error> {
    let text =
        core::str::from_utf8(span(line, from, to)).map_err(|_| invalid(name, "not ASCII"))?;
    let text = text.trim();
    let body = text.trim_start_matches(['+', '-']);
    if body.is_empty() || !body.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return Err(invalid(name, "must be a decimal number"));
    }
    text.parse::<f64>()
        .map_err(|_| invalid(name, "must be a decimal number"))
}

/// A field of the form sign, 5 digits, exponent sign, 1 digit, with an implied `0.` before
/// the digits: value = sign * 0.DDDDD * 10^exponent.
fn implied(line: &[u8], from: usize, name: &'static str) -> Result<f64, Error> {
    let bad = || invalid(name, "must be sign, 5 digits, exponent sign and digit");
    let Ok(&[sign, d1, d2, d3, d4, d5, esign, edigit]) =
        <&[u8; 8]>::try_from(span(line, from, from + 8))
    else {
        return Err(bad());
    };
    let neg = match sign {
        b'-' => true,
        b'+' | b' ' => false,
        _ => return Err(bad()),
    };
    if ![d1, d2, d3, d4, d5].iter().all(u8::is_ascii_digit)
        || !matches!(esign, b'+' | b'-' | b' ')
        || !edigit.is_ascii_digit()
    {
        return Err(bad());
    }
    // "-0.DDDDDe-X": built on the stack, parsed exactly.
    let buf: [u8; 11] = [
        if neg { b'-' } else { b'+' },
        b'0',
        b'.',
        d1,
        d2,
        d3,
        d4,
        d5,
        b'e',
        if esign == b'-' { b'-' } else { b'+' },
        edigit,
    ];
    let text = core::str::from_utf8(&buf).map_err(|_| bad())?;
    text.parse::<f64>().map_err(|_| bad())
}

fn blank(line: &[u8], pos: usize, name: &'static str) -> Result<(), Error> {
    if at(line, pos) == b' ' {
        Ok(())
    } else {
        Err(invalid(name, "must be a blank"))
    }
}

fn check_line(
    line: &str,
    number: u8,
    name: &'static str,
    sum_name: &'static str,
) -> Result<(), Error> {
    let bytes = line.as_bytes();
    if !line.is_ascii() || bytes.len() != 69 {
        return Err(invalid(name, "must be 69 ASCII characters"));
    }
    if at(bytes, 0) != b'0' + number || at(bytes, 1) != b' ' {
        return Err(invalid(name, "must start with its line number and a blank"));
    }
    let stored = at(bytes, 68);
    if !stored.is_ascii_digit() || stored - b'0' != tle_checksum(line.get(..68).unwrap_or("")) {
        return Err(invalid(sum_name, "does not match the digits of the line"));
    }
    Ok(())
}

fn in_range(v: f64, lo: f64, hi: f64, hi_open: bool, name: &'static str) -> Result<f64, Error> {
    if v >= lo && (v < hi || (!hi_open && v <= hi)) {
        Ok(v)
    } else {
        Err(invalid(name, "is outside its range"))
    }
}

type Line2 = (f64, f64, f64, f64, f64, f64, u32);

fn eccentricity(row: &[u8]) -> Result<f64, Error> {
    let Ok(&[e1, e2, e3, e4, e5, e6, e7]) = <&[u8; 7]>::try_from(span(row, 26, 33)) else {
        return Err(invalid("eccentricity", "must be 7 digits"));
    };
    if ![e1, e2, e3, e4, e5, e6, e7].iter().all(u8::is_ascii_digit) {
        return Err(invalid("eccentricity", "must be 7 digits"));
    }
    let buf = [b'0', b'.', e1, e2, e3, e4, e5, e6, e7];
    let text = core::str::from_utf8(&buf).map_err(|_| invalid("eccentricity", "not ASCII"))?;
    text.parse::<f64>()
        .map_err(|_| invalid("eccentricity", "must be 7 digits"))
}

fn parse_line2(row2: &[u8], satnum: u32) -> Result<Line2, Error> {
    if digits(row2, 2, 7, "line2.satnum")? != satnum {
        return Err(invalid("line2.satnum", "must equal the number of line 1"));
    }
    blank(row2, 7, "line2")?;
    let inclination = in_range(
        decimal(row2, 8, 16, "inclination")?,
        0.0,
        180.0,
        false,
        "inclination",
    )?;
    blank(row2, 16, "line2")?;
    let raan = in_range(decimal(row2, 17, 25, "raan")?, 0.0, 360.0, true, "raan")?;
    blank(row2, 25, "line2")?;
    let eccentricity = eccentricity(row2)?;
    blank(row2, 33, "line2")?;
    let arg_perigee = in_range(
        decimal(row2, 34, 42, "arg_perigee")?,
        0.0,
        360.0,
        true,
        "arg_perigee",
    )?;
    blank(row2, 42, "line2")?;
    let mean_anomaly = in_range(
        decimal(row2, 43, 51, "mean_anomaly")?,
        0.0,
        360.0,
        true,
        "mean_anomaly",
    )?;
    blank(row2, 51, "line2")?;
    let mean_motion = decimal(row2, 52, 63, "mean_motion")?;
    if mean_motion.is_nan() || mean_motion <= 0.0 {
        return Err(invalid("mean_motion", "must be greater than 0"));
    }
    let rev_number = digits(row2, 63, 68, "rev_number")?;
    Ok((
        inclination,
        raan,
        eccentricity,
        arg_perigee,
        mean_anomaly,
        mean_motion,
        rev_number,
    ))
}

/// Parse the two lines of a TLE into a [`Tle`].
/// Use it before you propagate a satellite with its mean elements.
///
/// # Usage
///
/// Pass line 1 and line 2 without the line end (a trailing `\r` or `\n` is removed). Each line
/// is 69 ASCII characters with a valid checksum. Angles come back in degrees, the mean motion
/// in rev/day, `bstar` in 1/earth radii. The checks run in this order: line 1 layout and
/// checksum, line 2 layout and checksum, then the fields of line 1 and line 2.
///
/// # Precision and provenance
///
/// Decimal text is converted with the correctly rounded `f64` parser. Column layout: Figure 11
/// of AIAA 2006-6753 Rev 3; checksum rule: Appendix B note 8; two-digit year rule: section II.E
/// (the cut at 57 is the choice made here); read: direct (`spec/tle.yaml`).
///
/// # Errors
///
/// [`Error::InvalidInput`] whose `name` is the first bad field: `"line1"`, `"line1.checksum"`,
/// `"line2"`, `"line2.checksum"`, `"satnum"`, `"classification"`, `"epoch_year"`,
/// `"epoch_day"`, `"ndot"`, `"nddot"`, `"bstar"`, `"ephemeris_type"`, `"element_number"`,
/// `"line2.satnum"`, `"inclination"`, `"raan"`, `"eccentricity"`, `"arg_perigee"`,
/// `"mean_anomaly"`, `"mean_motion"` or `"rev_number"`.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::tle::{parse_tle, tle_checksum};
/// // The 68 characters before the checksum digit; the digit is added with `tle_checksum`.
/// let b1 = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  473";
/// let b2 = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 4130";
/// let l1 = format!("{b1}{}", tle_checksum(b1));
/// let l2 = format!("{b2}{}", tle_checksum(b2));
/// let tle = parse_tle(&l1, &l2).unwrap();
/// assert_eq!(tle.satnum, 5);
/// assert_eq!(tle.epoch_year, 2000);
/// assert_eq!(tle.mean_motion, 10.82419157);
/// assert!(parse_tle("1", "2").is_err());
/// ```
///
/// # See also
///
/// [`tle_checksum`] is the checksum rule.
///
/// # References
///
/// - Vallado et al. (2006), Revisiting Spacetrack Report #3, Appendix B, Figure 11 (layout) and note 8 (checksum), pp. 30-31; role: algorithm; read: direct.
/// - Method: `docs/methods/tle.md#parse_tle`.
/// - Status: complete.
pub fn parse_tle(line1: &str, line2: &str) -> Result<Tle, Error> {
    let l1 = line1.trim_end_matches(['\r', '\n']);
    let l2 = line2.trim_end_matches(['\r', '\n']);
    check_line(l1, 1, "line1", "line1.checksum")?;
    check_line(l2, 2, "line2", "line2.checksum")?;
    let row1 = l1.as_bytes();
    let row2 = l2.as_bytes();

    let satnum = digits(row1, 2, 7, "satnum")?;
    let classification = at(row1, 7);
    if !classification.is_ascii_alphabetic() {
        return Err(invalid("classification", "must be a letter"));
    }
    blank(row1, 8, "line1")?;
    let mut designator = [0_u8; 8];
    designator.copy_from_slice(<&[u8; 8]>::try_from(span(row1, 9, 17)).unwrap_or(&[b' '; 8]));
    blank(row1, 17, "line1")?;
    let yy = digits(row1, 18, 20, "epoch_year")?;
    let epoch_year = if yy < 57 { 2000 + yy } else { 1900 + yy };
    let epoch_day = in_range(
        decimal(row1, 20, 32, "epoch_day")?,
        1.0,
        367.0,
        true,
        "epoch_day",
    )?;
    blank(row1, 32, "line1")?;
    let ndot = decimal(row1, 33, 43, "ndot")?;
    blank(row1, 43, "line1")?;
    let ndd = implied(row1, 44, "nddot")?;
    blank(row1, 52, "line1")?;
    let bstar = implied(row1, 53, "bstar")?;
    blank(row1, 61, "line1")?;
    if !at(row1, 62).is_ascii_digit() {
        return Err(invalid("ephemeris_type", "must be a digit"));
    }
    blank(row1, 63, "line1")?;
    let element_number = digits(row1, 64, 68, "element_number")?;

    let l2f = parse_line2(row2, satnum)?;
    Ok(Tle {
        satnum,
        classification,
        designator,
        epoch_year,
        epoch_day,
        ndot,
        nddot: ndd,
        bstar,
        ephemeris_type: at(row1, 62).wrapping_sub(b'0'),
        element_number,
        inclination: l2f.0,
        raan: l2f.1,
        eccentricity: l2f.2,
        arg_perigee: l2f.3,
        mean_anomaly: l2f.4,
        mean_motion: l2f.5,
        rev_number: l2f.6,
    })
}
