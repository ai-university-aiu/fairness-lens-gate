// Load the shared helpers - Purpose: Build documents and run commands
mod common;
// Import the helpers - Purpose: Use them by short names
use common::{check, policy, run, storage_with};
// Import the decimal type - Purpose: Check reading and writing of numbers
use fairness_lens_gate::decimal_number::{decimal_number_parse, decimal_number_to_text};
// Import the property testing tools - Purpose: Generate many inputs
use proptest::prelude::*;
// Import the JSON builder - Purpose: Write documents
use serde_json::{json, Value};

// Define a function called thousandths_metrics with four counts and a shift - Purpose: Build values that are exact decimals
fn thousandths_metrics(values: [i64; 4], shift: i64) -> Value {
    // Define the writer of one value - Purpose: Thousandths become a JSON number with exact digits
    let number = |value: i64| serde_json::from_str::<Value>(&format!("{}e-3", value + shift)).unwrap();
    // Return the document - Purpose: The same layout as the shared helper
    json!({"schema_version": 1, "model_class": "credit_decision", "slices": [{"slice": "group_a", "size": 500}, {"slice": "group_b", "size": 400}], "values": [{"slice": "group_a", "metric": "selection_rate", "value": number(values[0])}, {"slice": "group_b", "metric": "selection_rate", "value": number(values[1])}, {"slice": "group_a", "metric": "true_positive_rate", "value": number(values[2])}, {"slice": "group_b", "metric": "true_positive_rate", "value": number(values[3])}]})
}

// Generate the properties - Purpose: Each runs on many random inputs
proptest! {
    // Mark a test - Purpose: Run it with cargo test
    #[test]
    // Test the gap rule against whole-number arithmetic - Purpose: The outcome must match an independent calculation
    fn outcome_matches_integer_arithmetic(values in prop::array::uniform4(0i64..1000)) {
        // Run the gate - Purpose: Get the exit code
        let (code, _, _) = check(&policy(), &thousandths_metrics(values, 0));
        // Compute the expectation in thousandths - Purpose: Fifty thousandths is the limit
        let expected = if (values[0] - values[1]).abs() <= 50 && (values[2] - values[3]).abs() <= 50 { 0 } else { 1 };
        // Compare - Purpose: They must agree
        prop_assert_eq!(code, expected);
    }

    // Mark a test - Purpose: Run it with cargo test
    #[test]
    // Test shifting every value - Purpose: Only differences matter
    fn adding_a_constant_changes_no_report(values in prop::array::uniform4(0i64..1000), shift in -5000i64..5000) {
        // Compare the two reports - Purpose: Gaps and outcomes stay the same
        prop_assert_eq!(check(&policy(), &thousandths_metrics(values, 0)).1, check(&policy(), &thousandths_metrics(values, shift)).1);
    }

    // Mark a test - Purpose: Run it with cargo test
    #[test]
    // Test input order - Purpose: Reordering rows must not change one byte
    fn row_order_does_not_change_the_report(values in prop::array::uniform4(0i64..1000), turn in 0usize..4) {
        // Build the document - Purpose: Start in the usual order
        let mut document = thousandths_metrics(values, 0);
        // Run it - Purpose: Keep the bytes
        let before = run("check", &storage_with(&policy().to_string(), &document.to_string())).standard_output;
        // Rotate and reverse the rows - Purpose: A different order of the same rows
        document["values"].as_array_mut().unwrap().rotate_left(turn);
        // Reverse the slices - Purpose: A different order of the same slices
        document["slices"].as_array_mut().unwrap().reverse();
        // Compare the bytes - Purpose: Deterministic output
        prop_assert_eq!(before, run("check", &storage_with(&policy().to_string(), &document.to_string())).standard_output);
    }

    // Mark a test - Purpose: Run it with cargo test
    #[test]
    // Test removing any required row - Purpose: A missing number can never pass
    fn removing_any_value_fails_the_gate(values in prop::array::uniform4(0i64..1000), row in 0usize..4) {
        // Build the document - Purpose: Start complete
        let mut document = thousandths_metrics(values, 0);
        // Remove one row - Purpose: Make it incomplete
        document["values"].as_array_mut().unwrap().remove(row);
        // Expect a finding - Purpose: Fail closed
        prop_assert_eq!(check(&policy(), &document).0, 1);
    }

    // Mark a test - Purpose: Run it with cargo test
    #[test]
    // Test number text round trips - Purpose: No digit is lost
    fn decimal_text_round_trips(units in -1_000_000_000_000_000_000_000_000_000_000i128..=1_000_000_000_000_000_000_000_000_000_000i128) {
        // Write then read - Purpose: The same count must come back
        prop_assert_eq!(decimal_number_parse(&decimal_number_to_text(units)).unwrap(), units);
    }

    // Mark a test - Purpose: Run it with cargo test
    #[test]
    // Test that no input makes the number reader crash - Purpose: Hostile text is an error, not a panic
    fn number_reader_never_panics(text in "[-+0-9.eE]{0,60}") {
        // Call it - Purpose: Any result is acceptable
        let _ = decimal_number_parse(&text);
    }
}
