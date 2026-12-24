// Import the error helpers - Purpose: Report unreadable locations
use crate::error_model::{error_model_location, Outcome};
// Import the location parser - Purpose: Refuse cloud addresses honestly in the local form
use crate::location::{location_parse, LocationPlatform};
// Import interior mutability - Purpose: The fake records its calls
use std::cell::RefCell;
// Import the ordered map - Purpose: Hold the fake files
use std::collections::BTreeMap;
// Import the read trait - Purpose: Read a file only up to a bound
use std::io::Read;

// Define the trait called StorageAdapter - Purpose: The only door through which the program touches stored files
pub trait StorageAdapter {
    // Declare reading with a size bound - Purpose: Fetch the bytes of one location without ever holding more than the bound plus one
    fn storage_adapter_read_bytes(&self, location: &str, limit: usize) -> Outcome<Vec<u8>>;
    // Declare writing - Purpose: Store bytes at one location
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()>;
}

// Define the structure called LocalStorage - Purpose: The always-built implementation on the local filesystem
pub struct LocalStorage;

// Define a function called storage_adapter_require_local with a location - Purpose: Refuse cloud addresses because the local form has no cloud part
fn storage_adapter_require_local(location: &str) -> Outcome<String> {
    // Parse the location - Purpose: Learn its platform
    let parsed = location_parse(location)?;
    // Conditional block: cloud addresses need the cloud feature - Purpose: Stop with exit code three and a clear message
    if parsed.platform != LocationPlatform::Local {
        // Return the error - Purpose: Tell the user how to get cloud support
        return Err(error_model_location(&format!("the location {location} needs cloud support; rebuild with the feature cloud_storage")));
    }
    // Return the local path - Purpose: Hand it to the caller
    Ok(parsed.path)
}

// Implement the adapter for the local filesystem - Purpose: Make local files usable
impl StorageAdapter for LocalStorage {
    // Define reading - Purpose: Read at most one byte past the bound so that oversize is detected cheaply
    fn storage_adapter_read_bytes(&self, location: &str, limit: usize) -> Outcome<Vec<u8>> {
        // Require a local path - Purpose: This form has no cloud part
        let path = storage_adapter_require_local(location)?;
        // Build the error maker - Purpose: Every failure names the location
        let fail = |error: std::io::Error| error_model_location(&format!("cannot read {location}: {error}"));
        // Open the file - Purpose: Start reading
        let file = std::fs::File::open(&path).map_err(fail)?;
        // Create the buffer - Purpose: Collect the bytes
        let mut bytes = Vec::new();
        // Read up to one byte past the bound - Purpose: A larger file is seen as larger without being loaded
        file.take(limit as u64 + 1).read_to_end(&mut bytes).map_err(fail)?;
        // Return the bytes - Purpose: Hand them to the caller
        Ok(bytes)
    }
    // Define writing - Purpose: Write the whole file
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Require a local path - Purpose: This form has no cloud part
        let path = storage_adapter_require_local(location)?;
        // Write the bytes - Purpose: Map failures to exit code three
        std::fs::write(&path, bytes).map_err(|error| error_model_location(&format!("cannot write {location}: {error}")))
    }
}

// Derive an empty start for the fake - Purpose: Tests build it in one line
#[derive(Default)]
// Define the structure called MemoryStorage - Purpose: A fake that records calls so London School tests can check the conversation
pub struct MemoryStorage {
    // Field holding the files - Purpose: Location to bytes
    pub files: RefCell<BTreeMap<String, Vec<u8>>>,
    // Field holding the calls - Purpose: Record the order of use
    pub calls: RefCell<Vec<String>>,
}

// Implement the adapter for memory - Purpose: Let tests run without a disk
impl StorageAdapter for MemoryStorage {
    // Define reading - Purpose: Record the call and return the bytes
    fn storage_adapter_read_bytes(&self, location: &str, limit: usize) -> Outcome<Vec<u8>> {
        // Record the call - Purpose: Tests check which locations were asked for
        self.calls.borrow_mut().push(format!("read {location}"));
        // Fetch the file - Purpose: A missing file is a location error
        let bytes = self.files.borrow().get(location).cloned().ok_or_else(|| error_model_location(&format!("cannot read {location}")))?;
        // Return at most one byte past the bound - Purpose: Behave like the local form
        Ok(bytes.into_iter().take(limit + 1).collect())
    }
    // Define writing - Purpose: Record the call and keep the bytes
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Record the call - Purpose: Tests check what was written
        self.calls.borrow_mut().push(format!("write {location}"));
        // Keep the bytes - Purpose: Later reads see them
        self.files.borrow_mut().insert(location.to_string(), bytes.to_vec());
        // Return success - Purpose: Memory writes cannot fail
        Ok(())
    }
}
