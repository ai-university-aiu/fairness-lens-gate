// Import the report - Purpose: What is written
use crate::gate_evaluation::{LensOutcome, Report};

// Define a function called report_writer_to_json with a report - Purpose: The machine form
pub fn report_writer_to_json(report: &Report) -> String {
    // Return indented JSON with a final line break - Purpose: A report of only text and counts always serializes
    format!("{}\n", serde_json::to_string_pretty(report).expect("a report always serializes"))
}

// Define a function called report_writer_outcome_word with an outcome - Purpose: One spelling in both forms
fn report_writer_outcome_word(outcome: LensOutcome) -> &'static str {
    // Choose the word - Purpose: Match the JSON words
    match outcome { LensOutcome::Passed => "passed", LensOutcome::Failed => "failed", LensOutcome::Incomplete => "incomplete" }
}

// Define a function called report_writer_to_text with a report - Purpose: The form a person reads
pub fn report_writer_to_text(report: &Report) -> String {
    // Start with the verdict - Purpose: The answer first
    let mut lines = vec![format!("The gate {} for model class {}.", report_writer_outcome_word(report.outcome), report.model_class)];
    // Loop block: say each missing slice - Purpose: Completeness
    for item in &report.missing_slices { lines.push(format!("Missing slice: {} is required in slice group {} and was not supplied.", item.slice, item.group)); }
    // Loop block: say each small slice - Purpose: Noise guard
    for item in &report.undersized_slices { lines.push(format!("Undersized slice: {} in slice group {} has {} members and needs {}.", item.slice, item.group, item.size, item.minimum)); }
    // Loop block: say each absent number - Purpose: Completeness
    for item in &report.missing_values { lines.push(format!("Missing value: {} has no {} in slice group {}.", item.slice, item.metric, item.group)); }
    // Loop block: say each lens - Purpose: Verdict with its numbers
    for lens in &report.lenses {
        // Describe the numbers or their absence - Purpose: Never invent a gap
        let detail = match (&lens.gap, &lens.lowest_slice, &lens.highest_slice) { (Some(gap), Some(low), Some(high)) => format!("gap {gap} against a maximum of {}, lowest {low}, highest {high}", lens.maximum_gap), _ => "not judged because evidence is missing or too small".to_string() };
        // Add the line - Purpose: One lens per line
        lines.push(format!("Lens {} on slice group {}: {}, {detail}.", lens.metric, lens.group, report_writer_outcome_word(lens.outcome)));
    }
    // Loop block: say each disagreement - Purpose: The clean lens must not be read alone
    for item in &report.conflicts { lines.push(format!("Lens conflict on slice group {}: {} passed while {} failed.", item.group, item.passed_metrics.join(", "), item.failed_metrics.join(", "))); }
    // Conditional block: say which slices were not judged - Purpose: Nothing is silently dropped
    if !report.unlisted_slices.is_empty() { lines.push(format!("Supplied slices the policy does not name, not judged: {}.", report.unlisted_slices.join(", "))); }
    // Conditional block: say which metrics were not judged - Purpose: Nothing is silently dropped
    if !report.unlisted_metrics.is_empty() { lines.push(format!("Supplied metrics the policy does not name, not judged: {}.", report.unlisted_metrics.join(", "))); }
    // Add the warning - Purpose: A pass is not proof of fairness
    lines.push(report.notice.to_string());
    // Return the joined text - Purpose: One line per statement
    lines.join("\n") + "\n"
}
