// Import the command runner - Purpose: Drive the program
use fairness_lens_gate::command_line::command_line_execute;
// Import the local storage - Purpose: Read the case files
use fairness_lens_gate::storage_adapter::LocalStorage;
// Import the JSON value - Purpose: Compare reports
use serde_json::Value;

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test every recorded case - Purpose: Fixed inputs must give the expected report and exit code
fn conformance_cases_give_expected_reports() {
    // Find the cases folder - Purpose: Work from any directory
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance/cases");
    // Collect the case folders - Purpose: One folder is one case
    let mut cases: Vec<_> = std::fs::read_dir(&root).unwrap().map(|entry| entry.unwrap().path()).collect();
    // Sort them - Purpose: Deterministic order
    cases.sort();
    // Confirm the suite is present - Purpose: An empty folder must not pass
    assert_eq!(cases.len(), 8);
    // Loop block: for each case, run and compare - Purpose: Exit code, report and repeatability
    for case in cases {
        // Name a file of the case - Purpose: Build full paths
        let file = |name: &str| case.join(name).to_string_lossy().to_string();
        // Build the arguments - Purpose: The documented command
        let arguments: Vec<String> = ["fairness_lens_gate", "check", "--metrics", &file("metrics.json"), "--policy", &file("policy.json")].iter().map(|text| text.to_string()).collect();
        // Run once - Purpose: The result under test
        let first = command_line_execute(&arguments, &LocalStorage);
        // Run again - Purpose: Check byte-for-byte repeatability
        let second = command_line_execute(&arguments, &LocalStorage);
        // Read the expected exit code - Purpose: Recorded beside the inputs
        let expected_code: i32 = std::fs::read_to_string(file("expected_exit_code.txt")).unwrap().trim().parse().unwrap();
        // Compare exit codes - Purpose: Name the case on failure
        assert_eq!(first.exit_code, expected_code, "{}", case.display());
        // Compare the bytes of the two runs - Purpose: Same input, same answer
        assert_eq!(first.standard_output, second.standard_output);
        // Conditional block: cases with a report compare it - Purpose: Error cases print none
        if let Ok(expected) = std::fs::read_to_string(file("expected_report.json")) {
            // Compare as documents - Purpose: Layout is not part of the contract
            assert_eq!(serde_json::from_str::<Value>(&first.standard_output).unwrap(), serde_json::from_str::<Value>(&expected).unwrap(), "{}", case.display());
        }
    }
}
