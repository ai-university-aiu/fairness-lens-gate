// Import exact decimals - Purpose: Read the values
use crate::decimal_number::decimal_number_parse;
// Import the error helpers - Purpose: Report bad metrics files
use crate::error_model::{error_model_schema, Outcome};
// Import the shared name rule of this tool - Purpose: Both files follow it
use crate::policy::policy_check_name;
// Import strict parsing - Purpose: Refuse repeated keys
use crate::strict_json::strict_json_parse;
// Import derived reading - Purpose: Map JSON onto structures
use serde::Deserialize;
// Import the ordered map - Purpose: Sorted and repeat free
use std::collections::BTreeMap;

// Derive reading - Purpose: Map JSON onto the structure
#[derive(Deserialize)]
// Apply the refusal - Purpose: Strict documents
#[serde(deny_unknown_fields)]
// Define the structure called MetricsDocument - Purpose: The file as written
struct MetricsDocument {
    // Field holding the version - Purpose: Refuse unknown formats
    schema_version: u64,
    // Field holding the class - Purpose: Choose the policy
    model_class: String,
    // Field holding the slices - Purpose: Names and sizes
    slices: Vec<SliceDocument>,
    // Field holding the values - Purpose: The supplied numbers
    values: Vec<ValueDocument>,
}

// Derive reading - Purpose: Map JSON onto the structure
#[derive(Deserialize)]
// Apply the refusal - Purpose: Strict documents
#[serde(deny_unknown_fields)]
// Define the structure called SliceDocument - Purpose: One slice as written
struct SliceDocument {
    // Field holding the name - Purpose: Match the policy
    slice: String,
    // Field holding the member count - Purpose: The size guard
    size: u64,
}

// Derive reading - Purpose: Map JSON onto the structure
#[derive(Deserialize)]
// Apply the refusal - Purpose: Strict documents
#[serde(deny_unknown_fields)]
// Define the structure called ValueDocument - Purpose: One number as written
struct ValueDocument {
    // Field holding the slice - Purpose: Which group
    slice: String,
    // Field holding the metric - Purpose: Which lens
    metric: String,
    // Field holding the value with its written digits - Purpose: Exact reading
    value: serde_json::Number,
}

// Define the structure called SliceMetrics - Purpose: The checked supplied numbers
pub struct SliceMetrics {
    // Field holding the class - Purpose: Choose the policy
    pub model_class: String,
    // Field holding the size of each slice - Purpose: Sorted by name
    pub sizes: BTreeMap<String, u64>,
    // Field holding each value in units by slice then metric - Purpose: Sorted lookup
    pub values: BTreeMap<String, BTreeMap<String, i128>>,
}

// Define a function called slice_metrics_load with bytes - Purpose: Read and check the whole metrics file
pub fn slice_metrics_load(bytes: &[u8]) -> Outcome<SliceMetrics> {
    // Parse strictly - Purpose: Refuse repeated keys
    let value = strict_json_parse("metrics file", bytes)?;
    // Map onto the structure - Purpose: Refuse unknown fields and wrong types
    let document: MetricsDocument = serde_json::from_value(value).map_err(|error| error_model_schema(&format!("metrics file: {error}")))?;
    // Conditional block: version and size bounds - Purpose: Never guess a format and never run away
    if document.schema_version != 1 || document.slices.len() > 10_000 || document.values.len() > 100_000 { return Err(error_model_schema("metrics file: schema_version must be 1, with at most 10000 slices and 100000 values")); }
    // Check the class name - Purpose: Usable in messages
    policy_check_name(&document.model_class)?;
    // Create the size map - Purpose: Collect slices
    let mut sizes = BTreeMap::new();
    // Loop block: check each slice - Purpose: Names and repeats
    for row in document.slices {
        // Check the slice name - Purpose: Usable in reports
        policy_check_name(&row.slice)?;
        // Conditional block: refuse a repeated slice - Purpose: Two sizes would be ambiguous
        if sizes.insert(row.slice, row.size).is_some() { return Err(error_model_schema("metrics file: a slice is listed twice")); }
    }
    // Create the value map - Purpose: Collect numbers
    let mut values: BTreeMap<String, BTreeMap<String, i128>> = BTreeMap::new();
    // Loop block: check each value - Purpose: Known slice, usable metric, exact number, no repeat
    for row in document.values {
        // Check the metric name - Purpose: Usable in reports
        policy_check_name(&row.metric)?;
        // Conditional block: the slice must be listed - Purpose: A value without a size cannot be trusted
        if !sizes.contains_key(&row.slice) { return Err(error_model_schema("metrics file: a value names a slice that is not listed in slices")); }
        // Read the number exactly - Purpose: No rounding
        let units = decimal_number_parse(&row.value.to_string())?;
        // Conditional block: refuse a repeated pair - Purpose: Two values would be ambiguous
        if values.entry(row.slice).or_default().insert(row.metric, units).is_some() { return Err(error_model_schema("metrics file: a slice and metric pair is listed twice")); }
    }
    // Return the checked numbers - Purpose: Ready for judging
    Ok(SliceMetrics { model_class: document.model_class, sizes, values })
}
