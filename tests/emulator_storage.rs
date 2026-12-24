// Build these tests only with cloud support - Purpose: The default build has no cloud code
#![cfg(feature = "cloud_storage")]
// Load the shared helpers - Purpose: Build documents
mod common;
// Import the helpers - Purpose: Use them by short names
use common::{metrics, policy};
// Import process running - Purpose: Run the real program as a user would
use std::process::Command;

// Define a function called enabled with a name - Purpose: Stay off the network unless asked
fn enabled(name: &str) -> bool {
    // Read the switch - Purpose: Opt in only
    let on = std::env::var("EMULATOR_TESTS").is_ok_and(|value| value == "1");
    // Conditional block: say that it was skipped - Purpose: A skip is never silent
    if !on { println!("SKIPPED {name}: set EMULATOR_TESTS=1 to run against the local emulator"); }
    // Return the switch - Purpose: The caller decides
    on
}

// Define a function called request with a method, address, headers and body - Purpose: A minimal web request to set up emulator data
fn request(method: &str, port: u16, path: &str, headers: &[String], body: &str) -> u16 {
    // Import the traits - Purpose: Write and read the socket
    use std::io::{Read, Write};
    // Connect - Purpose: A missing emulator fails the test loudly
    let mut socket = std::net::TcpStream::connect(("127.0.0.1", port)).expect("the emulator does not answer");
    // Write the request - Purpose: Close after one answer
    write!(socket, "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Length: {}\r\n{}\r\n{body}", body.len(), headers.iter().map(|line| format!("{line}\r\n")).collect::<String>()).unwrap();
    // Create the answer buffer - Purpose: Collect the reply
    let mut answer = String::new();
    // Read the reply - Purpose: Get the status
    let _ = socket.read_to_string(&mut answer);
    // Return the status number - Purpose: The second word
    answer.split_whitespace().nth(1).and_then(|word| word.parse().ok()).unwrap_or(0)
}

// Define a function called run_tool with environment settings and arguments - Purpose: Run the built program and keep its code and output
fn run_tool(environment: &[(&str, &str)], arguments: &[&str]) -> (i32, String, String) {
    // Run the program - Purpose: A real process with the chosen settings
    let output = Command::new(env!("CARGO_BIN_EXE_fairness_lens_gate")).args(arguments).envs(environment.iter().copied()).output().unwrap();
    // Return code and streams - Purpose: For the checks
    (output.status.code().unwrap_or(-1), String::from_utf8_lossy(&output.stdout).to_string(), String::from_utf8_lossy(&output.stderr).to_string())
}

// Define a function called local_file with a name and a text - Purpose: Make an input file in the build folder
fn local_file(name: &str, text: &str) -> String {
    // Build the path - Purpose: A folder that the build tool cleans up
    let path = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    // Write the file - Purpose: Ready to read
    std::fs::write(&path, text).unwrap();
    // Return the path - Purpose: For the command
    path
}

// Define a function called round_trip with a label, settings and a bucket address - Purpose: Write a report to the store, then read it back as an input
fn round_trip(label: &str, environment: &[(&str, &str)], root: &str) {
    // Make the local inputs - Purpose: A conflicting case
    let (policy_path, metrics_path) = (local_file(&format!("{label}_policy.json"), &policy().to_string()), local_file(&format!("{label}_metrics.json"), &metrics(0.4, 0.4, 0.8, 0.6).to_string()));
    // Name the stored report - Purpose: One object
    let stored = format!("{root}/report.json");
    // Write the report to the store - Purpose: The write path of the adapter
    let (code, _, message) = run_tool(environment, &["check", "--metrics", &metrics_path, "--policy", &policy_path, "--output", &stored]);
    // Expect the finding code, not a write failure - Purpose: The write worked
    assert_eq!(code, 1, "{label} write: {message}");
    // Read the stored report back as a metrics input - Purpose: The read path; a report is not a metrics file so the answer is a schema error that proves the bytes arrived
    let (code, _, message) = run_tool(environment, &["check", "--metrics", &stored, "--policy", &policy_path]);
    // Expect a schema error about the metrics file - Purpose: Read, not merely reached
    assert!(code == 2 && message.contains("metrics file"), "{label} read: {code} {message}");
    // Ask for a missing object - Purpose: Exit code three
    let (code, _, _) = run_tool(environment, &["check", "--metrics", &format!("{root}/none.json"), "--policy", &policy_path]);
    // Expect three - Purpose: Follow the contract
    assert_eq!(code, 3, "{label} missing");
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test the Amazon form against moto - Purpose: Write, read and miss
fn amazon_form_works_against_the_emulator() {
    // Conditional block: skip unless asked - Purpose: No network by default
    if !enabled("amazon") { return; }
    // Create the bucket - Purpose: A name unique to this tool
    assert_eq!(request("PUT", 5001, "/fairness-lens-gate-test", &[], ""), 200);
    // Run the round trip with dummy credentials - Purpose: Never a real cloud
    round_trip("amazon", &[("AWS_ENDPOINT", "http://127.0.0.1:5001"), ("AWS_ALLOW_HTTP", "true"), ("AWS_ACCESS_KEY_ID", "dummy"), ("AWS_SECRET_ACCESS_KEY", "dummy"), ("AWS_REGION", "us-east-1")], "s3://fairness-lens-gate-test/run");
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test reading the Google form against fake gcs server - Purpose: That emulator refuses the library's upload, so only reads are tried
fn google_form_reads_against_the_emulator() {
    // Conditional block: skip unless asked - Purpose: No network by default
    if !enabled("google") { return; }
    // Create the bucket - Purpose: An existing bucket answers conflict, which is also fine
    assert!([200, 409].contains(&request("POST", 4443, "/storage/v1/b", &["Content-Type: application/json".to_string()], "{\"name\":\"fairness-lens-gate-test\"}")));
    // Seed an object by the plain upload interface - Purpose: Data to read
    assert_eq!(request("POST", 4443, "/upload/storage/v1/b/fairness-lens-gate-test/o?uploadType=media&name=metrics.json", &["Content-Type: application/json".to_string()], &metrics(0.4, 0.4, 0.8, 0.6).to_string()), 200);
    // Make the local policy - Purpose: The other input
    let policy_path = local_file("google_policy.json", &policy().to_string());
    // Run with the stored metrics - Purpose: The read path
    let (code, output, message) = run_tool(&[("STORAGE_EMULATOR_HOST", "127.0.0.1:4443")], &["check", "--metrics", "gs://fairness-lens-gate-test/metrics.json", "--policy", &policy_path]);
    // Expect the finding with a report - Purpose: The bytes were read and judged
    assert!(code == 1 && output.contains("lens"), "{code} {message}");
    // Ask for a missing object - Purpose: Exit code three
    assert_eq!(run_tool(&[("STORAGE_EMULATOR_HOST", "127.0.0.1:4443")], &["check", "--metrics", "gs://fairness-lens-gate-test/none.json", "--policy", &policy_path]).0, 3);
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test the Azure form against Azurite - Purpose: Write, read and miss
fn azure_form_works_against_the_emulator() {
    // Conditional block: skip unless asked - Purpose: No network by default
    if !enabled("azure") { return; }
    // Run the round trip with the library's built-in emulator account - Purpose: The container fairness-lens-gate-test must already exist
    round_trip("azure", &[("AZURE_STORAGE_USE_EMULATOR", "true")], "abfss://fairness-lens-gate-test/run");
}
