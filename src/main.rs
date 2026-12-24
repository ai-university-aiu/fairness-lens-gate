// Import the command runner - Purpose: The program core
use fairness_lens_gate::command_line::command_line_execute;
// Import the write trait - Purpose: Print without panicking
use std::io::Write;

// Define the main function - Purpose: Connect the core to the process
fn main() {
    // Collect the arguments - Purpose: Text that is not valid Unicode is replaced and then refused by the reader
    let arguments: Vec<String> = std::env::args_os().map(|argument| argument.to_string_lossy().into_owned()).collect();
    // Run and catch any crash - Purpose: An internal error is exit code four
    let result = std::panic::catch_unwind(|| run(&arguments));
    // Exit with the code - Purpose: Four when the core crashed
    std::process::exit(result.unwrap_or(4));
}

// Define a function called run with the arguments - Purpose: Execute and print
fn run(arguments: &[String]) -> i32 {
    // Choose the storage - Purpose: Cloud addresses need the feature
    #[cfg(not(feature = "cloud_storage"))]
    // Use local files - Purpose: The default build
    let storage = fairness_lens_gate::storage_adapter::LocalStorage;
    // Choose the storage for a cloud build - Purpose: Local paths still work
    #[cfg(feature = "cloud_storage")]
    // Start the cloud storage - Purpose: A failed start is exit code three
    let Ok(storage) = fairness_lens_gate::cloud_storage::CloudStorage::cloud_storage_from_environment() else { return 3 };
    // Execute the command - Purpose: Get the result
    let result = command_line_execute(arguments, &storage);
    // Print the messages - Purpose: A closed pipe is ignored for messages
    let _ = std::io::stderr().write_all(result.standard_error.as_bytes());
    // Print the report - Purpose: An undelivered report must not look like a pass
    let written = std::io::stdout().write_all(result.standard_output.as_bytes()).and_then(|()| std::io::stdout().flush());
    // Return the exit code - Purpose: Three when the report could not be delivered
    if written.is_err() { 3 } else { result.exit_code }
}
