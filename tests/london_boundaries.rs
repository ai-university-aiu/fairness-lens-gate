// Load the shared helpers - Purpose: Build documents and run commands
mod common;
// Import the helpers - Purpose: Use them by short names
use common::{metrics, policy, run, storage_with};
// Import the command runner and its input bound - Purpose: Drive it with chosen arguments
use fairness_lens_gate::command_line::{command_line_execute, INPUT_LIMIT};
// Import the error helpers - Purpose: A failing fake returns them
use fairness_lens_gate::error_model::{error_model_location, Outcome};
// Import the storage interface - Purpose: Make stand-ins
use fairness_lens_gate::storage_adapter::{MemoryStorage, StorageAdapter};

// Define a function called arguments_of with words - Purpose: Build an argument list briefly
fn arguments_of(words: &[&str]) -> Vec<String> {
    // Return owned words - Purpose: The runner takes strings
    words.iter().map(|word| word.to_string()).collect()
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test the conversation with storage - Purpose: Policy then metrics are read and nothing is written
fn check_reads_two_files_and_writes_none() {
    // Build the fake - Purpose: Record calls
    let storage = storage_with(&policy().to_string(), &metrics(0.4, 0.4, 0.7, 0.7).to_string());
    // Run check - Purpose: No output location
    run("check", &storage);
    // Expect exactly the two reads - Purpose: No hidden access
    assert_eq!(*storage.calls.borrow(), vec!["read policy.json", "read metrics.json"]);
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test the output option - Purpose: The report goes to the named location and not to standard output
fn check_writes_the_report_to_the_output_location() {
    // Build the fake - Purpose: Record calls
    let storage = storage_with(&policy().to_string(), &metrics(0.4, 0.4, 0.7, 0.7).to_string());
    // Run with an output - Purpose: Ask for a written report
    let result = command_line_execute(&arguments_of(&["fairness_lens_gate", "check", "--metrics", "metrics.json", "--policy", "policy.json", "--output", "report.json"]), &storage);
    // Expect success and silence - Purpose: The report went to the location
    assert!(result.exit_code == 0 && result.standard_output.is_empty());
    // Expect one write after the reads - Purpose: Order of use
    assert_eq!(storage.calls.borrow().last().unwrap(), "write report.json");
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test that an output equal to an input is refused - Purpose: Evidence is never overwritten by the report
fn output_over_an_input_is_refused() {
    // Build the fake - Purpose: Record calls
    let storage = storage_with(&policy().to_string(), &metrics(0.4, 0.4, 0.7, 0.7).to_string());
    // Run with the metrics file as output - Purpose: The mistake
    let result = command_line_execute(&arguments_of(&["fairness_lens_gate", "check", "--metrics", "metrics.json", "--policy", "policy.json", "--output", "metrics.json"]), &storage);
    // Expect a configuration error - Purpose: Follow the contract
    assert_eq!(result.exit_code, 2);
    // Expect no use of storage - Purpose: Refused before anything happens
    assert!(storage.calls.borrow().is_empty());
}

// Define the structure called WriteRefusingStorage - Purpose: A stand-in whose writes fail
struct WriteRefusingStorage(MemoryStorage);

// Implement the interface for the stand-in - Purpose: Reads work and writes do not
impl StorageAdapter for WriteRefusingStorage {
    // Define reading - Purpose: Pass through
    fn storage_adapter_read_bytes(&self, location: &str, limit: usize) -> Outcome<Vec<u8>> {
        // Delegate - Purpose: Use the inner fake
        self.0.storage_adapter_read_bytes(location, limit)
    }
    // Define writing - Purpose: Always fail
    fn storage_adapter_write_bytes(&self, _location: &str, _bytes: &[u8]) -> Outcome<()> {
        // Return the failure - Purpose: As a full disk would
        Err(error_model_location("cannot write"))
    }
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test a failing write - Purpose: Exit code three, never a silent success
fn failed_write_gives_exit_code_three() {
    // Build the stand-in - Purpose: Writes fail
    let storage = WriteRefusingStorage(storage_with(&policy().to_string(), &metrics(0.4, 0.4, 0.7, 0.7).to_string()));
    // Run with an output - Purpose: Force the write
    let result = command_line_execute(&arguments_of(&["fairness_lens_gate", "check", "--metrics", "metrics.json", "--policy", "policy.json", "--output", "r.json"]), &storage);
    // Expect three - Purpose: Follow the contract
    assert_eq!(result.exit_code, 3);
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test the size bound - Purpose: An oversized file is a schema error
fn oversized_input_is_refused() {
    // Pad the metrics past the bound - Purpose: Spaces are still valid JSON
    let padded = format!("{}{}", metrics(0.4, 0.4, 0.7, 0.7), " ".repeat(INPUT_LIMIT));
    // Expect two - Purpose: Refuse it
    assert_eq!(run("check", &storage_with(&policy().to_string(), &padded)).exit_code, 2);
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test argument mistakes and help - Purpose: Usage errors are two and help is zero
fn usage_errors_and_help() {
    // Make an empty store - Purpose: It must not be needed
    let storage = MemoryStorage::default();
    // Expect two for a missing argument - Purpose: Configuration error
    assert_eq!(command_line_execute(&arguments_of(&["fairness_lens_gate", "check"]), &storage).exit_code, 2);
    // Ask for help - Purpose: Not an error
    let help = command_line_execute(&arguments_of(&["fairness_lens_gate", "--help"]), &storage);
    // Expect zero with text - Purpose: Help is printed
    assert!(help.exit_code == 0 && help.standard_output.contains("explain"));
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test hostile key text - Purpose: A file must not be able to send control sequences to the terminal through an error message
fn error_messages_hold_no_control_characters() {
    // Loop block: for each way a name reaches a message - Purpose: Repeated key and unknown field
    for metrics_text in ["{\"a\\u001bb\":1,\"a\\u001bb\":2}", "{\"a\\u001bb\":1}"] {
        // Run the gate - Purpose: Both are schema errors
        let result = run("check", &storage_with(&policy().to_string(), metrics_text));
        // Expect two - Purpose: Follow the contract
        assert_eq!(result.exit_code, 2);
        // Expect only the final line break as a control character - Purpose: Safe to print
        assert_eq!(result.standard_error.chars().filter(|character| character.is_control()).count(), 1, "{:?}", result.standard_error);
    }
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test very deep nesting - Purpose: It is an error, not a stack crash
fn deeply_nested_input_is_refused() {
    // Build a hundred thousand open brackets - Purpose: Far past any sane document
    let deep = "[".repeat(100_000);
    // Expect two - Purpose: Refused by the parser bound
    assert_eq!(run("check", &storage_with(&policy().to_string(), &deep)).exit_code, 2);
}
