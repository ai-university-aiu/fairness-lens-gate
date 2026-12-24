// Import the JSON value - Purpose: Load documents
use serde_json::Value;

// Define a function called load with a path under the repository - Purpose: Read one JSON file
fn load(path: &std::path::Path) -> Value {
    // Read and parse - Purpose: Fail with the path shown
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|_| panic!("{}", path.display()))).unwrap()
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test the published schemas against the recorded cases - Purpose: The schemas must describe what the tool really reads and writes
fn conformance_files_match_the_published_schemas() {
    // Find the repository root - Purpose: Work from any directory
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // Loop block: for each pair of schema and file name - Purpose: Policy, metrics and report
    for (schema_name, file_name) in [("policy", "policy.json"), ("metrics", "metrics.json"), ("report", "expected_report.json")] {
        // Build the validator - Purpose: Compile the schema once
        let validator = jsonschema::validator_for(&load(&root.join(format!("schemas/{schema_name}.schema.json")))).unwrap();
        // Loop block: for each case that has the file, validate it - Purpose: Every document must conform
        for entry in std::fs::read_dir(root.join("conformance/cases")).unwrap() {
            // Name the file - Purpose: Some cases have no report
            let path = entry.unwrap().path().join(file_name);
            // Conditional block: validate existing files - Purpose: Name the failing one
            if path.exists() { assert!(validator.is_valid(&load(&path)), "{}", path.display()); }
        }
        // Expect an unknown field to be refused - Purpose: The schema is not a rubber stamp
        assert!(!validator.is_valid(&serde_json::json!({"extra": 1})));
    }
}
