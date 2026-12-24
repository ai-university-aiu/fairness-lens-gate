// Import the error helpers - Purpose: Report numbers that cannot be held exactly
use crate::error_model::{error_model_schema, Outcome};

// Define the constant called DECIMAL_PLACES - Purpose: Eighteen places hold every digit ordinary tools print
const DECIMAL_PLACES: i64 = 18;
// Define the constant called UNITS_PER_ONE - Purpose: One is this many smallest units
const UNITS_PER_ONE: i128 = 1_000_000_000_000_000_000;
// Define the constant called LARGEST_UNITS - Purpose: One trillion in units, so a difference of two values cannot overflow
const LARGEST_UNITS: i128 = 1_000_000_000_000 * UNITS_PER_ONE;

// Define a function called decimal_number_parse with a number text - Purpose: Turn written digits into an exact count of units without binary rounding
pub fn decimal_number_parse(text: &str) -> Outcome<i128> {
    // Define the error maker - Purpose: Every refusal quotes the start of the number
    let fail = || error_model_schema(&format!("the number {} cannot be held exactly: at most 18 decimal places and a size of at most one trillion", text.chars().take(40).collect::<String>()));
    // Split off the sign - Purpose: Work on the size first
    let (negative, unsigned) = match text.strip_prefix('-') { Some(rest) => (true, rest), None => (false, text) };
    // Split off the power of ten - Purpose: Forms such as 5e-3 are ordinary JSON
    let (mantissa, power_text) = unsigned.split_once(['e', 'E']).unwrap_or((unsigned, "0"));
    // Read the power - Purpose: A power too large to read is refused
    let power: i64 = power_text.parse().map_err(|_| fail())?;
    // Split the whole and fraction digits - Purpose: The point only sets the scale
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    // Join the digits - Purpose: One string of digits with a scale
    let joined = format!("{whole}{fraction}");
    // Conditional block: only digits are allowed - Purpose: Anything else is not a number
    if whole.is_empty() || !joined.bytes().all(|byte| byte.is_ascii_digit()) { return Err(fail()); }
    // Drop leading zeros - Purpose: They carry no size
    let digits = joined.trim_start_matches('0');
    // Conditional block: nothing left means zero - Purpose: Zero needs no scale
    if digits.is_empty() { return Ok(0); }
    // Drop trailing zeros - Purpose: They do not use up decimal places
    let significant = digits.trim_end_matches('0');
    // Count how far the last significant digit sits from the smallest unit - Purpose: Negative means too many places
    let zeros = DECIMAL_PLACES.saturating_add(power).saturating_sub(fraction.len() as i64).saturating_add((digits.len() - significant.len()) as i64);
    // Conditional block: the value must fit in the places and the size - Purpose: Thirty-one digits is the most that one trillion needs
    if zeros < 0 || zeros.saturating_add(significant.len() as i64) > 31 { return Err(fail()); }
    // Compute the count of units - Purpose: At most thirty-one digits fits a 128-bit integer
    let units = significant.parse::<i128>().map_err(|_| fail())? * 10i128.pow(zeros as u32);
    // Conditional block: refuse values beyond one trillion - Purpose: Keep arithmetic far from overflow
    if units > LARGEST_UNITS { return Err(fail()); }
    // Return the signed count - Purpose: Hand it to the caller
    Ok(if negative { -units } else { units })
}

// Define a function called decimal_number_to_text with a count of units - Purpose: Write the shortest exact decimal form
pub fn decimal_number_to_text(units: i128) -> String {
    // Choose the sign - Purpose: Written once in front
    let sign = if units < 0 { "-" } else { "" };
    // Take the size - Purpose: Split into whole and fraction
    let size = units.unsigned_abs();
    // Write whole part and eighteen fraction digits - Purpose: Then trim the needless zeros
    let written = format!("{sign}{}.{:018}", size / UNITS_PER_ONE as u128, size % UNITS_PER_ONE as u128);
    // Return without trailing zeros or a bare point - Purpose: The shortest form
    written.trim_end_matches('0').trim_end_matches('.').to_string()
}
