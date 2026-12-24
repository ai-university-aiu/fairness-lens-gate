// Load the shared helpers - Purpose: Build documents and run commands
mod common;
// Import the helpers - Purpose: Use them by short names
use common::{check, metrics, policy, run, storage_with};
// Import the JSON builder - Purpose: Write expected values
use serde_json::{json, Value};

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test that clean numbers pass - Purpose: Exit code zero and the warning against over-reading a pass
fn gate_passes_when_every_lens_is_within_limits() {
    // Check matching numbers - Purpose: Both gaps are small
    let (code, report, _) = check(&policy(), &metrics(0.41, 0.42, 0.70, 0.71));
    // Expect success - Purpose: Nothing is wrong
    assert_eq!(code, 0);
    // Expect the outcome word - Purpose: Say passed
    assert_eq!(report["outcome"], "passed");
    // Expect the warning - Purpose: A pass is not proof of fairness
    assert!(report["notice"].as_str().unwrap().contains("not proof that a model is fair"));
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test the headline case - Purpose: One lens passes while the other fails
fn gate_reports_a_lens_conflict() {
    // Check numbers where selection is close and true positive is far apart - Purpose: The problem this tool exists for
    let (code, report, _) = check(&policy(), &metrics(0.41, 0.42, 0.80, 0.60));
    // Expect a finding - Purpose: The gate fails
    assert_eq!(code, 1);
    // Expect the conflict - Purpose: Name both sides
    assert_eq!(report["conflicts"], json!([{"group": "group", "passed_metrics": ["selection_rate"], "failed_metrics": ["true_positive_rate"]}]));
    // Expect the gap text - Purpose: Exact decimal arithmetic
    assert_eq!(report["lenses"][1]["gap"], "0.2");
    // Expect the counts - Purpose: Conflicts are counted apart from missing items
    assert_eq!(report["summary"], json!({"missing_slices": 0, "undersized_slices": 0, "missing_values": 0, "exceeded_gaps": 1, "conflicts": 1}));
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test the boundary - Purpose: A gap equal to the limit passes although binary floating point would call it larger
fn gate_passes_a_gap_exactly_at_the_limit() {
    // Check a gap of exactly five hundredths - Purpose: 0.55 minus 0.50 is above 0.05 in binary floating point
    let (code, report, _) = check(&policy(), &metrics(0.55, 0.50, 0.70, 0.70));
    // Expect success - Purpose: At the limit is allowed
    assert_eq!(code, 0);
    // Expect the exact gap - Purpose: No rounding noise
    assert_eq!(report["lenses"][0]["gap"], "0.05");
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test a missing lens - Purpose: Removing the awkward numbers must not produce a pass
fn gate_fails_when_a_required_metric_is_absent() {
    // Start from clean numbers - Purpose: Only the absence is wrong
    let mut document = metrics(0.41, 0.42, 0.70, 0.71);
    // Keep only the selection rows - Purpose: Drop the second lens
    document["values"].as_array_mut().unwrap().truncate(2);
    // Check - Purpose: Run the gate
    let (code, report, _) = check(&policy(), &document);
    // Expect a finding - Purpose: Missing is failing
    assert_eq!(code, 1);
    // Expect two missing values - Purpose: One per slice
    assert_eq!(report["summary"]["missing_values"], 2);
    // Expect an incomplete lens without a gap - Purpose: Never call it passed
    assert_eq!(report["lenses"][1]["outcome"], "incomplete");
    // Expect no conflict - Purpose: An absent lens is not a disagreement
    assert_eq!(report["summary"]["conflicts"], 0);
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test a missing slice - Purpose: Omitting a group must not hide it
fn gate_fails_when_a_required_slice_is_absent() {
    // Start from clean numbers - Purpose: Only the absence is wrong
    let mut document = metrics(0.41, 0.42, 0.70, 0.71);
    // Remove the second slice and its rows - Purpose: The group disappears
    document["slices"].as_array_mut().unwrap().truncate(1);
    // Keep the rows of the first slice - Purpose: Rows for unlisted slices would be a schema error
    document["values"].as_array_mut().unwrap().retain(|row| row["slice"] == "group_a");
    // Check - Purpose: Run the gate
    let (code, report, _) = check(&policy(), &document);
    // Expect a finding - Purpose: Missing is failing
    assert_eq!(code, 1);
    // Expect the slice by name - Purpose: Say which
    assert_eq!(report["missing_slices"], json!([{"group": "group", "slice": "group_b"}]));
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test a tiny slice - Purpose: Noisy numbers are not judged as clean
fn gate_fails_when_a_slice_is_too_small() {
    // Start from clean numbers - Purpose: Only the size is wrong
    let mut document = metrics(0.41, 0.42, 0.70, 0.71);
    // Shrink the second slice - Purpose: Below the minimum of thirty
    document["slices"][1]["size"] = json!(29);
    // Check - Purpose: Run the gate
    let (code, report, _) = check(&policy(), &document);
    // Expect a finding - Purpose: The gate fails
    assert_eq!(code, 1);
    // Expect the sizes - Purpose: Say how short it is
    assert_eq!(report["undersized_slices"], json!([{"group": "group", "slice": "group_b", "size": 29, "minimum": 30}]));
    // Expect no gap - Purpose: A noisy gap is not reported as a result
    assert_eq!(report["lenses"][0]["gap"], Value::Null);
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test unlisted items - Purpose: Extra numbers are shown and not judged
fn gate_lists_unlisted_slices_and_metrics() {
    // Start from clean numbers - Purpose: Add extras only
    let mut document = metrics(0.41, 0.42, 0.70, 0.71);
    // Add an extra slice - Purpose: Not named by the policy
    document["slices"].as_array_mut().unwrap().push(json!({"slice": "group_c", "size": 90}));
    // Add an extra metric row - Purpose: Not named by the policy
    document["values"].as_array_mut().unwrap().push(json!({"slice": "group_c", "metric": "accuracy", "value": 0.1}));
    // Check - Purpose: Run the gate
    let (code, report, _) = check(&policy(), &document);
    // Expect success - Purpose: Extras are not findings
    assert_eq!(code, 0);
    // Expect the slice listed - Purpose: Nothing is silently dropped
    assert_eq!(report["unlisted_slices"], json!(["group_c"]));
    // Expect the metric listed - Purpose: Nothing is silently dropped
    assert_eq!(report["unlisted_metrics"], json!(["accuracy"]));
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test the plain words form - Purpose: A reviewer can read why
fn explain_says_why_in_sentences() {
    // Run explain on the headline case - Purpose: Same files as check
    let result = run("explain", &storage_with(&policy().to_string(), &metrics(0.41, 0.42, 0.80, 0.60).to_string()));
    // Expect the same exit code as check - Purpose: The two commands must agree
    assert_eq!(result.exit_code, 1);
    // Loop block: for each phrase, look for it - Purpose: Group, lens, verdict, conflict and warning are all said
    for phrase in ["true_positive_rate", "failed", "conflict", "slice group group", "not proof that a model is fair"] {
        // Expect the phrase - Purpose: Fail with the text shown
        assert!(result.standard_output.contains(phrase), "{phrase}: {}", result.standard_output);
    }
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test bad documents - Purpose: Every schema problem gives exit code two
fn schema_problems_give_exit_code_two() {
    // Keep the good policy text - Purpose: Vary one side at a time
    let good_policy = policy().to_string();
    // Keep the good metrics text - Purpose: Vary one side at a time
    let good_metrics = metrics(0.4, 0.4, 0.7, 0.7).to_string();
    // Build bad metrics documents - Purpose: One fault each
    let bad_metrics = [
        // A model class the policy does not know - Purpose: Never guess a policy
        good_metrics.replace("credit_decision", "other_class"),
        // A repeated key - Purpose: Two readers could see different numbers
        good_metrics.replacen("\"model_class\"", "\"model_class\":\"x\",\"model_class\"", 1),
        // A repeated key spelled with an escape - Purpose: Same key after decoding
        good_metrics.replacen("\"model_class\"", "\"model\\u005fclass\":\"x\",\"model_class\"", 1),
        // An unknown field - Purpose: A typing mistake must not be ignored
        good_metrics.replacen('{', "{\"extra\":1,", 1),
        // A value for a slice that is not listed - Purpose: Inconsistent input
        good_metrics.replace("\"slice\":\"group_b\",\"value\"", "\"slice\":\"group_z\",\"value\""),
        // Text where a number belongs - Purpose: Wrong type
        good_metrics.replace(":0.4}", ":\"0.4\"}"),
        // Too many decimal places - Purpose: Exactness has a bound
        good_metrics.replace(":0.7}", ":0.1234567890123456789}"),
        // A huge magnitude - Purpose: Bounded arithmetic
        good_metrics.replace(":0.7}", ":1e300}"),
        // A wrong version - Purpose: Unknown formats are refused
        good_metrics.replace("\"schema_version\":1", "\"schema_version\":2"),
        // Broken text - Purpose: Not a document
        "{".to_string(),
    ];
    // Loop block: for each bad metrics document, expect two - Purpose: And a message
    for text in bad_metrics {
        // Confirm the edit changed the text - Purpose: A test that edits nothing proves nothing
        assert_ne!(text, good_metrics);
        // Run the gate - Purpose: Use the good policy
        let result = run("check", &storage_with(&good_policy, &text));
        // Expect two with a message - Purpose: Say what is wrong
        assert!(result.exit_code == 2 && !result.standard_error.is_empty(), "{text}");
    }
    // Build bad policy documents - Purpose: One fault each
    let bad_policy = [
        // Only one lens - Purpose: A single lens is what the tool exists to prevent
        good_policy.replace(",{\"maximum_gap\":0.05,\"metric\":\"true_positive_rate\"}", ""),
        // A negative limit - Purpose: Meaningless
        good_policy.replace("0.05", "-0.05"),
        // A one-slice group - Purpose: Nothing to compare
        good_policy.replace(",\"group_b\"", ""),
        // A repeated slice - Purpose: A mistake
        good_policy.replace("\"group_b\"", "\"group_a\""),
        // A repeated metric - Purpose: A mistake
        good_policy.replace("true_positive_rate", "selection_rate"),
        // A minimum of zero - Purpose: The size guard cannot be switched off by zero
        good_policy.replace("\"minimum_slice_size\":30", "\"minimum_slice_size\":0"),
        // An empty name - Purpose: Names must say something
        good_policy.replace("\"name\":\"group\"", "\"name\":\"\""),
    ];
    // Loop block: for each bad policy, expect two - Purpose: And check that the edit really happened
    for text in bad_policy {
        // Confirm the edit changed the text - Purpose: A test that edits nothing proves nothing
        assert_ne!(text, good_policy);
        // Expect two - Purpose: Refuse the policy
        assert_eq!(run("check", &storage_with(&text, &good_metrics)).exit_code, 2, "{text}");
    }
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test missing files and cloud addresses - Purpose: Unreadable input gives exit code three
fn unreadable_input_gives_exit_code_three() {
    // Run with an empty store - Purpose: Both files are missing
    let result = run("check", &fairness_lens_gate::storage_adapter::MemoryStorage::default());
    // Expect three - Purpose: Follow the contract
    assert_eq!(result.exit_code, 3);
}
