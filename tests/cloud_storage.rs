// Build these tests only with cloud support - Purpose: The default build has no cloud code
#![cfg(feature = "cloud_storage")]
// Load the shared helpers - Purpose: Build documents
mod common;
// Import the helpers - Purpose: Use them by short names
use common::{metrics, policy};
// Import the cloud storage and its factory - Purpose: The adapter under test
use fairness_lens_gate::cloud_storage::{CloudStorage, CloudStoreFactory};
// Import the command runner - Purpose: Drive it end to end
use fairness_lens_gate::command_line::command_line_execute;
// Import the outcome type - Purpose: The factory returns it
use fairness_lens_gate::error_model::Outcome;
// Import the parsed location - Purpose: The factory receives it
use fairness_lens_gate::location::{location_parse, ParsedLocation};
// Import the interface - Purpose: Read and write through it
use fairness_lens_gate::storage_adapter::StorageAdapter;
// Import the in-memory object store - Purpose: A simulated cloud
use object_store::{memory::InMemory, ObjectStore};
// Import shared ownership - Purpose: One store for every call
use std::sync::Arc;

// Define the structure called SimulatedFactory - Purpose: Hand out one in-memory store
struct SimulatedFactory(Arc<InMemory>);

// Implement the factory - Purpose: Stand in for the three platforms
impl CloudStoreFactory for SimulatedFactory {
    // Define opening - Purpose: Always the same store
    fn cloud_storage_open_store(&self, _location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>> {
        // Return the shared store - Purpose: Ignore the address
        Ok(self.0.clone())
    }
}

// Define a function called simulated with no inputs - Purpose: A cloud storage over memory
fn simulated() -> CloudStorage {
    // Build it - Purpose: Use the simulated factory
    CloudStorage::cloud_storage_new(Box::new(SimulatedFactory(Arc::new(InMemory::new())))).unwrap()
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test a whole run on each address form - Purpose: Same report and exit code wherever the files live
fn check_runs_on_every_address_form() {
    // Loop block: for each platform address - Purpose: Three forms
    for root in ["gs://bucket/run", "s3://bucket/run", "abfss://container@account.dfs.core.windows.net/run"] {
        // Build the storage - Purpose: Fresh each time
        let storage = simulated();
        // Name the three objects - Purpose: Two inputs and one output
        let (policy_location, metrics_location, output) = (format!("{root}/policy.json"), format!("{root}/metrics.json"), format!("{root}/report.json"));
        // Seed the policy - Purpose: Written through the adapter
        storage.storage_adapter_write_bytes(&policy_location, policy().to_string().as_bytes()).unwrap();
        // Seed the metrics - Purpose: A conflicting case
        storage.storage_adapter_write_bytes(&metrics_location, metrics(0.4, 0.4, 0.8, 0.6).to_string().as_bytes()).unwrap();
        // Build the arguments - Purpose: The documented command
        let arguments: Vec<String> = ["fairness_lens_gate", "check", "--metrics", &metrics_location, "--policy", &policy_location, "--output", &output].iter().map(|text| text.to_string()).collect();
        // Run - Purpose: Judge
        assert_eq!(command_line_execute(&arguments, &storage).exit_code, 1, "{root}");
        // Read the report back - Purpose: It must have been stored
        let report = storage.storage_adapter_read_bytes(&output, 1_000_000).unwrap();
        // Expect the verdict - Purpose: The stored report is complete
        assert!(String::from_utf8(report).unwrap().contains("\"outcome\": \"failed\""));
    }
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test missing and oversized objects - Purpose: Exit code three for missing, and reading stops past the bound
fn cloud_reads_are_bounded_and_missing_objects_fail() {
    // Build the storage - Purpose: Empty
    let storage = simulated();
    // Expect a location error - Purpose: Nothing is there
    assert!(storage.storage_adapter_read_bytes("s3://bucket/none.json", 10).is_err());
    // Store a large object - Purpose: Larger than the bound
    storage.storage_adapter_write_bytes("s3://bucket/big.json", &[b' '; 1000]).unwrap();
    // Expect only one byte past the bound - Purpose: Oversize is detected without holding everything
    assert_eq!(storage.storage_adapter_read_bytes("s3://bucket/big.json", 10).unwrap().len(), 11);
    // Expect a bucket alone to be refused - Purpose: No object is named
    assert!(location_parse("s3://bucket").is_err());
}
