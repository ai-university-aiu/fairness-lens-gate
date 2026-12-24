// Allow helpers a test file does not use - Purpose: Each test file uses its own subset
#![allow(dead_code)]
// Import the command runner - Purpose: Drive the program as a user would
use fairness_lens_gate::command_line::{command_line_execute, CommandResult};
// Import the fake storage - Purpose: Keep tests off the disk
use fairness_lens_gate::storage_adapter::MemoryStorage;
// Import the JSON builder - Purpose: Write test documents briefly
use serde_json::{json, Value};

// Define a function called policy with no inputs - Purpose: A made-up policy with two lenses and one slice group
pub fn policy() -> Value {
    // Return the document - Purpose: Tests change parts of it
    json!({"schema_version": 1, "model_classes": {"credit_decision": {"minimum_slice_size": 30, "slice_groups": [{"name": "group", "slices": ["group_a", "group_b"]}], "required_metrics": [{"metric": "selection_rate", "maximum_gap": 0.05}, {"metric": "true_positive_rate", "maximum_gap": 0.05}]}}})
}

// Define a function called metrics with four values - Purpose: A made-up metrics file for the two slices
pub fn metrics(selection_a: f64, selection_b: f64, positive_a: f64, positive_b: f64) -> Value {
    // Return the document - Purpose: Tests change parts of it
    json!({"schema_version": 1, "model_class": "credit_decision", "slices": [{"slice": "group_a", "size": 500}, {"slice": "group_b", "size": 400}], "values": [{"slice": "group_a", "metric": "selection_rate", "value": selection_a}, {"slice": "group_b", "metric": "selection_rate", "value": selection_b}, {"slice": "group_a", "metric": "true_positive_rate", "value": positive_a}, {"slice": "group_b", "metric": "true_positive_rate", "value": positive_b}]})
}

// Define a function called storage_with two texts - Purpose: Put a policy and a metrics file into the fake store
pub fn storage_with(policy_text: &str, metrics_text: &str) -> MemoryStorage {
    // Create the fake - Purpose: Start empty
    let storage = MemoryStorage::default();
    // Add the policy - Purpose: Name it as the commands do
    storage.files.borrow_mut().insert("policy.json".to_string(), policy_text.as_bytes().to_vec());
    // Add the metrics - Purpose: Name it as the commands do
    storage.files.borrow_mut().insert("metrics.json".to_string(), metrics_text.as_bytes().to_vec());
    // Return the fake - Purpose: Hand it to the test
    storage
}

// Define a function called run with a command and a storage - Purpose: Execute one command on the two files
pub fn run(command: &str, storage: &MemoryStorage) -> CommandResult {
    // Build the arguments - Purpose: The documented command form
    let arguments: Vec<String> = ["fairness_lens_gate", command, "--metrics", "metrics.json", "--policy", "policy.json"].iter().map(|text| text.to_string()).collect();
    // Execute - Purpose: Run the program core
    command_line_execute(&arguments, storage)
}

// Define a function called check with two documents - Purpose: Run check and parse the report
pub fn check(policy_document: &Value, metrics_document: &Value) -> (i32, Value, String) {
    // Run the command - Purpose: Use the fake store
    let result = run("check", &storage_with(&policy_document.to_string(), &metrics_document.to_string()));
    // Parse the output - Purpose: Errors print no report
    let report = serde_json::from_str(&result.standard_output).unwrap_or(Value::Null);
    // Return the parts - Purpose: Tests look at all three
    (result.exit_code, report, result.standard_error)
}
