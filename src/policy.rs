// Import exact decimals - Purpose: Read the limits
use crate::decimal_number::decimal_number_parse;
// Import the error helpers - Purpose: Report bad policies
use crate::error_model::{error_model_schema, Outcome};
// Import strict parsing - Purpose: Refuse repeated keys
use crate::strict_json::strict_json_parse;
// Import derived reading - Purpose: Map JSON onto structures
use serde::Deserialize;
// Import the ordered collections - Purpose: Sorted and repeat free
use std::collections::{BTreeMap, BTreeSet};

// Derive reading and refuse unknown fields - Purpose: A typing mistake must not be ignored
#[derive(Deserialize)]
// Apply the refusal - Purpose: Strict documents
#[serde(deny_unknown_fields)]
// Define the structure called PolicyDocument - Purpose: The file as written
struct PolicyDocument {
    // Field holding the version - Purpose: Refuse unknown formats
    schema_version: u64,
    // Field holding the classes - Purpose: One policy per model class
    model_classes: BTreeMap<String, ClassDocument>,
}

// Derive reading - Purpose: Map JSON onto the structure
#[derive(Deserialize)]
// Apply the refusal - Purpose: Strict documents
#[serde(deny_unknown_fields)]
// Define the structure called ClassDocument - Purpose: One class as written
struct ClassDocument {
    // Field holding the smallest slice - Purpose: Guard against noisy numbers
    minimum_slice_size: u64,
    // Field holding the groups - Purpose: Which slices are compared
    slice_groups: Vec<GroupDocument>,
    // Field holding the lenses - Purpose: Which metrics are required
    required_metrics: Vec<MetricDocument>,
}

// Derive reading - Purpose: Map JSON onto the structure
#[derive(Deserialize)]
// Apply the refusal - Purpose: Strict documents
#[serde(deny_unknown_fields)]
// Define the structure called GroupDocument - Purpose: One slice group as written
struct GroupDocument {
    // Field holding the name - Purpose: Name it in reports
    name: String,
    // Field holding the slices - Purpose: Compared with one another
    slices: Vec<String>,
}

// Derive reading - Purpose: Map JSON onto the structure
#[derive(Deserialize)]
// Apply the refusal - Purpose: Strict documents
#[serde(deny_unknown_fields)]
// Define the structure called MetricDocument - Purpose: One required metric as written
struct MetricDocument {
    // Field holding the metric - Purpose: Match the metrics file
    metric: String,
    // Field holding the limit with its written digits - Purpose: Exact reading
    maximum_gap: serde_json::Number,
}

// Define the structure called ClassPolicy - Purpose: The checked requirements of one model class
pub struct ClassPolicy {
    // Field holding the smallest slice - Purpose: The size guard
    pub minimum_slice_size: u64,
    // Field holding the groups with their slices - Purpose: Sorted by name
    pub slice_groups: BTreeMap<String, BTreeSet<String>>,
    // Field holding each required metric and its limit in units - Purpose: Sorted by name
    pub required_metrics: BTreeMap<String, i128>,
}

// Define a function called policy_check_name with a name - Purpose: Names must be short, visible text
pub fn policy_check_name(name: &str) -> Outcome<()> {
    // Conditional block: refuse empty, long or control characters - Purpose: Reports stay readable and safe to print
    if name.is_empty() || name.chars().count() > 200 || name.chars().any(char::is_control) { return Err(error_model_schema("every name must be 1 to 200 characters without control characters")); }
    // Return success - Purpose: The name is usable
    Ok(())
}

// Define a function called policy_check_class with a class as written - Purpose: Turn it into checked requirements
fn policy_check_class(class: ClassDocument) -> Outcome<ClassPolicy> {
    // Conditional block: the size guard must be at least one - Purpose: It cannot be switched off with zero
    if class.minimum_slice_size < 1 { return Err(error_model_schema("minimum_slice_size must be at least 1")); }
    // Conditional block: bound the lists - Purpose: At least one group and two lenses, and no runaway sizes
    if class.slice_groups.is_empty() || class.slice_groups.len() > 100 || class.required_metrics.len() < 2 || class.required_metrics.len() > 100 { return Err(error_model_schema("each model class needs 1 to 100 slice groups and 2 to 100 required metrics")); }
    // Create the group map - Purpose: Collect checked groups
    let mut slice_groups = BTreeMap::new();
    // Loop block: check each group - Purpose: Names, size and repeats
    for group in class.slice_groups {
        // Check the group name - Purpose: Usable in reports
        policy_check_name(&group.name)?;
        // Conditional block: a group compares 2 to 1000 slices - Purpose: One slice has nothing to compare with
        if group.slices.len() < 2 || group.slices.len() > 1000 { return Err(error_model_schema("each slice group needs 2 to 1000 slices")); }
        // Create the slice set - Purpose: Detect repeats
        let mut slices = BTreeSet::new();
        // Loop block: check each slice - Purpose: Usable and not repeated
        for slice in group.slices {
            // Check the slice name - Purpose: Usable in reports
            policy_check_name(&slice)?;
            // Conditional block: refuse a repeated slice - Purpose: It is a mistake
            if !slices.insert(slice) { return Err(error_model_schema("a slice is listed twice in one slice group")); }
        }
        // Conditional block: refuse a repeated group - Purpose: One definition per group
        if slice_groups.insert(group.name, slices).is_some() { return Err(error_model_schema("a slice group name is used twice")); }
    }
    // Create the metric map - Purpose: Collect checked lenses
    let mut required_metrics = BTreeMap::new();
    // Loop block: check each metric - Purpose: Name, limit and repeats
    for metric in class.required_metrics {
        // Check the metric name - Purpose: Usable in reports
        policy_check_name(&metric.metric)?;
        // Read the limit exactly - Purpose: No rounding
        let limit = decimal_number_parse(&metric.maximum_gap.to_string())?;
        // Conditional block: a gap is never negative - Purpose: A negative limit is a mistake
        if limit < 0 { return Err(error_model_schema("maximum_gap must be zero or more")); }
        // Conditional block: refuse a repeated metric - Purpose: One limit per metric
        if required_metrics.insert(metric.metric, limit).is_some() { return Err(error_model_schema("a required metric is listed twice")); }
    }
    // Return the checked class - Purpose: Ready for judging
    Ok(ClassPolicy { minimum_slice_size: class.minimum_slice_size, slice_groups, required_metrics })
}

// Define a function called policy_load with bytes - Purpose: Read and check the whole policy file
pub fn policy_load(bytes: &[u8]) -> Outcome<BTreeMap<String, ClassPolicy>> {
    // Parse strictly - Purpose: Refuse repeated keys
    let value = strict_json_parse("policy file", bytes)?;
    // Map onto the structure - Purpose: Refuse unknown fields and wrong types
    let document: PolicyDocument = serde_json::from_value(value).map_err(|error| error_model_schema(&format!("policy file: {error}")))?;
    // Conditional block: only version one is known - Purpose: Never guess a format
    if document.schema_version != 1 || document.model_classes.is_empty() { return Err(error_model_schema("policy file: schema_version must be 1 and model_classes must not be empty")); }
    // Create the result map - Purpose: Collect checked classes
    let mut classes = BTreeMap::new();
    // Loop block: check every class, chosen or not - Purpose: A broken policy is found early
    for (name, class) in document.model_classes {
        // Check the class name - Purpose: Usable in reports
        policy_check_name(&name)?;
        // Keep the checked class - Purpose: Store it
        classes.insert(name, policy_check_class(class)?);
    }
    // Return the classes - Purpose: Hand them to the caller
    Ok(classes)
}
