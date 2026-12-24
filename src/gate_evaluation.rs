// Import exact decimals - Purpose: Write gaps without rounding
use crate::decimal_number::decimal_number_to_text;
// Import the checked policy - Purpose: The requirements
use crate::policy::ClassPolicy;
// Import the checked numbers - Purpose: The evidence
use crate::slice_metrics::SliceMetrics;
// Import derived writing - Purpose: Reports become JSON
use serde::Serialize;
// Import the ordered set - Purpose: Sorted lists without repeats
use std::collections::BTreeSet;

// Define the constant called NOTICE - Purpose: A pass must never be read as proof of fairness
pub const NOTICE: &str = "Passing this gate is not proof that a model is fair. It only checks that the required numbers were supplied and are within the limits the policy names; it does not check how they were computed.";

// Derive writing - Purpose: Part of the report
#[derive(Serialize)]
// Define the structure called GroupSlice - Purpose: Name one missing slice
pub struct GroupSlice {
    // Field holding the group - Purpose: Where it was required
    pub group: String,
    // Field holding the slice - Purpose: Which one
    pub slice: String,
}

// Derive writing - Purpose: Part of the report
#[derive(Serialize)]
// Define the structure called UndersizedSlice - Purpose: Name one slice that is too small
pub struct UndersizedSlice {
    // Field holding the group - Purpose: Where it was required
    pub group: String,
    // Field holding the slice - Purpose: Which one
    pub slice: String,
    // Field holding its size - Purpose: What was supplied
    pub size: u64,
    // Field holding the minimum - Purpose: What was needed
    pub minimum: u64,
}

// Derive writing - Purpose: Part of the report
#[derive(Serialize)]
// Define the structure called MissingValue - Purpose: Name one absent number
pub struct MissingValue {
    // Field holding the group - Purpose: Where it was required
    pub group: String,
    // Field holding the slice - Purpose: Which one
    pub slice: String,
    // Field holding the metric - Purpose: Which lens
    pub metric: String,
}

// Derive writing and comparing - Purpose: Part of the report
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
// Write the variants in lower case - Purpose: The report words
#[serde(rename_all = "lowercase")]
// Define the enumeration called LensOutcome - Purpose: The three things a lens can be
pub enum LensOutcome {
    // Variant for within the limit - Purpose: Clean
    Passed,
    // Variant for over the limit - Purpose: A finding
    Failed,
    // Variant for not judgeable - Purpose: Never counted as clean
    Incomplete,
}

// Derive writing - Purpose: Part of the report
#[derive(Serialize)]
// Define the structure called Lens - Purpose: One required metric on one slice group
pub struct Lens {
    // Field holding the group - Purpose: Which comparison
    pub group: String,
    // Field holding the metric - Purpose: Which lens
    pub metric: String,
    // Field holding the outcome - Purpose: The verdict
    pub outcome: LensOutcome,
    // Field holding the gap as decimal text or nothing - Purpose: Exact digits
    pub gap: Option<String>,
    // Field holding the limit - Purpose: What it was compared with
    pub maximum_gap: String,
    // Field holding the lowest slice - Purpose: Say who is behind
    pub lowest_slice: Option<String>,
    // Field holding the highest slice - Purpose: Say who is ahead
    pub highest_slice: Option<String>,
}

// Derive writing - Purpose: Part of the report
#[derive(Serialize)]
// Define the structure called Conflict - Purpose: Lenses that disagree on one group
pub struct Conflict {
    // Field holding the group - Purpose: Which comparison
    pub group: String,
    // Field holding the clean lenses - Purpose: One side
    pub passed_metrics: Vec<String>,
    // Field holding the failing lenses - Purpose: The other side
    pub failed_metrics: Vec<String>,
}

// Derive writing - Purpose: Part of the report
#[derive(Serialize)]
// Define the structure called Summary - Purpose: Count each kind of finding apart
pub struct Summary {
    // Field counting missing slices - Purpose: Completeness
    pub missing_slices: usize,
    // Field counting small slices - Purpose: Noise guard
    pub undersized_slices: usize,
    // Field counting absent numbers - Purpose: Completeness
    pub missing_values: usize,
    // Field counting failed lenses - Purpose: Limits
    pub exceeded_gaps: usize,
    // Field counting disagreements - Purpose: Lens conflicts
    pub conflicts: usize,
}

// Derive writing - Purpose: The whole report
#[derive(Serialize)]
// Define the structure called Report - Purpose: Everything the gate found, in a fixed field order
pub struct Report {
    // Field holding the version - Purpose: Name the format
    pub schema_version: u64,
    // Field holding the tool - Purpose: Say who judged
    pub tool: &'static str,
    // Field holding the tool version - Purpose: Say which release
    pub tool_version: &'static str,
    // Field holding the class - Purpose: Which policy applied
    pub model_class: String,
    // Field holding passed or failed - Purpose: The verdict
    pub outcome: LensOutcome,
    // Field holding the warning - Purpose: Travel with every report
    pub notice: &'static str,
    // Field holding the counts - Purpose: Quick reading
    pub summary: Summary,
    // Field listing missing slices - Purpose: Detail
    pub missing_slices: Vec<GroupSlice>,
    // Field listing small slices - Purpose: Detail
    pub undersized_slices: Vec<UndersizedSlice>,
    // Field listing absent numbers - Purpose: Detail
    pub missing_values: Vec<MissingValue>,
    // Field listing every lens - Purpose: Detail
    pub lenses: Vec<Lens>,
    // Field listing disagreements - Purpose: Detail
    pub conflicts: Vec<Conflict>,
    // Field listing supplied slices the policy does not name - Purpose: Nothing is silently dropped
    pub unlisted_slices: Vec<String>,
    // Field listing supplied metrics the policy does not name - Purpose: Nothing is silently dropped
    pub unlisted_metrics: Vec<String>,
}

// Define a function called gate_evaluation_judge_lens with a group, its slices, a metric, its limit, the numbers and the smallest size - Purpose: Judge one lens, never calling absent or noisy evidence clean
fn gate_evaluation_judge_lens(group: &str, slices: &BTreeSet<String>, metric: &str, limit: i128, numbers: &SliceMetrics, minimum: u64) -> Lens {
    // Collect each usable value with its slice - Purpose: Usable means listed, large enough and supplied
    let usable: Vec<(i128, &String)> = slices.iter().filter(|slice| numbers.sizes.get(*slice).is_some_and(|size| *size >= minimum)).filter_map(|slice| numbers.values.get(slice).and_then(|row| row.get(metric)).map(|value| (*value, slice))).collect();
    // Start an incomplete lens - Purpose: The answer unless every slice is usable
    let mut lens = Lens { group: group.to_string(), metric: metric.to_string(), outcome: LensOutcome::Incomplete, gap: None, maximum_gap: decimal_number_to_text(limit), lowest_slice: None, highest_slice: None };
    // Conditional block: judge only a complete set - Purpose: A partial comparison could hide the worst slice
    if usable.len() == slices.len() && let (Some(low), Some(high)) = (usable.iter().min(), usable.iter().max()) {
        // Compute the gap - Purpose: Highest minus lowest, exactly
        let gap = high.0 - low.0;
        // Set the outcome - Purpose: Equal to the limit is allowed
        lens.outcome = if gap <= limit { LensOutcome::Passed } else { LensOutcome::Failed };
        // Record the gap - Purpose: Exact text
        lens.gap = Some(decimal_number_to_text(gap));
        // Record the lowest slice - Purpose: Ties go to the first name
        lens.lowest_slice = Some(low.1.clone());
        // Record the highest slice - Purpose: Ties at zero gap name the first name on both sides
        lens.highest_slice = Some(if gap == 0 { low.1.clone() } else { high.1.clone() });
    }
    // Return the lens - Purpose: Hand it to the report
    lens
}

// Define a function called gate_evaluation_evaluate with the class requirements and the numbers - Purpose: Apply every gate and assemble the report
pub fn gate_evaluation_evaluate(policy: &ClassPolicy, numbers: &SliceMetrics) -> Report {
    // Create the missing slice list - Purpose: Collect findings
    let mut missing_slices = Vec::new();
    // Create the small slice list - Purpose: Collect findings
    let mut undersized_slices = Vec::new();
    // Create the absent value list - Purpose: Collect findings
    let mut missing_values = Vec::new();
    // Create the lens list - Purpose: Collect verdicts
    let mut lenses = Vec::new();
    // Create the conflict list - Purpose: Collect disagreements
    let mut conflicts = Vec::new();
    // Loop block: for each slice group in name order - Purpose: Check slices then lenses
    for (group, slices) in &policy.slice_groups {
        // Loop block: for each required slice - Purpose: Present, large enough and complete
        for slice in slices {
            // Choose by size - Purpose: Absent, small or usable
            match numbers.sizes.get(slice) {
                // Record an absent slice - Purpose: Required means present
                None => missing_slices.push(GroupSlice { group: group.clone(), slice: slice.clone() }),
                // Record a small slice - Purpose: Noisy numbers are not judged
                Some(size) if *size < policy.minimum_slice_size => undersized_slices.push(UndersizedSlice { group: group.clone(), slice: slice.clone(), size: *size, minimum: policy.minimum_slice_size }),
                // Accept the size - Purpose: Nothing to record
                Some(_) => {}
            }
            // Conditional block: a supplied slice must have every required value - Purpose: Name each absent number
            if numbers.sizes.contains_key(slice) {
                // Loop block: for each required metric without a value - Purpose: Record it
                for metric in policy.required_metrics.keys().filter(|metric| !numbers.values.get(slice).is_some_and(|row| row.contains_key(*metric))) {
                    // Record the absence - Purpose: Required means present
                    missing_values.push(MissingValue { group: group.clone(), slice: slice.clone(), metric: metric.clone() });
                }
            }
        }
        // Judge every required lens for the group - Purpose: In metric name order
        let judged: Vec<Lens> = policy.required_metrics.iter().map(|(metric, limit)| gate_evaluation_judge_lens(group, slices, metric, *limit, numbers, policy.minimum_slice_size)).collect();
        // Define a picker of metric names by outcome - Purpose: Both sides of a conflict
        let named = |wanted: LensOutcome| judged.iter().filter(|lens| lens.outcome == wanted).map(|lens| lens.metric.clone()).collect::<Vec<String>>();
        // Collect the two sides - Purpose: Clean and failing
        let (passed_metrics, failed_metrics) = (named(LensOutcome::Passed), named(LensOutcome::Failed));
        // Conditional block: both sides present is a conflict - Purpose: The clean lens must not be read alone
        if !passed_metrics.is_empty() && !failed_metrics.is_empty() { conflicts.push(Conflict { group: group.clone(), passed_metrics, failed_metrics }); }
        // Keep the lenses - Purpose: Add them to the report
        lenses.extend(judged);
    }
    // Gather every required slice name - Purpose: Find the extras
    let required: BTreeSet<&String> = policy.slice_groups.values().flatten().collect();
    // List supplied slices that are not required - Purpose: Show them
    let unlisted_slices = numbers.sizes.keys().filter(|slice| !required.contains(slice)).cloned().collect();
    // List supplied metrics that are not required - Purpose: Show them once each
    let unlisted_metrics: BTreeSet<&String> = numbers.values.values().flat_map(|row| row.keys()).filter(|metric| !policy.required_metrics.contains_key(*metric)).collect();
    // Count the failed lenses - Purpose: Part of the summary
    let exceeded_gaps = lenses.iter().filter(|lens| lens.outcome == LensOutcome::Failed).count();
    // Decide the verdict - Purpose: Passed only when nothing is absent, small or over
    let clean = missing_slices.is_empty() && undersized_slices.is_empty() && missing_values.is_empty() && lenses.iter().all(|lens| lens.outcome == LensOutcome::Passed);
    // Count each kind - Purpose: Missing items and conflicts stay apart
    let summary = Summary { missing_slices: missing_slices.len(), undersized_slices: undersized_slices.len(), missing_values: missing_values.len(), exceeded_gaps, conflicts: conflicts.len() };
    // Choose the verdict word - Purpose: Passed or failed
    let outcome = if clean { LensOutcome::Passed } else { LensOutcome::Failed };
    // Return the report - Purpose: Hand it to the writer
    Report { schema_version: 1, tool: "fairness_lens_gate", tool_version: env!("CARGO_PKG_VERSION"), model_class: numbers.model_class.clone(), outcome, notice: NOTICE, summary, missing_slices, undersized_slices, missing_values, lenses, conflicts, unlisted_slices, unlisted_metrics: unlisted_metrics.into_iter().cloned().collect() }
}
