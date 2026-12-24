// Import the error helpers - Purpose: Report unreadable locations
use crate::error_model::{error_model_location, Outcome};
// Import the location parser - Purpose: Split addresses
use crate::location::{location_parse, LocationPlatform, ParsedLocation};
// Import the interface and the local form - Purpose: Local paths still work in a cloud build
use crate::storage_adapter::{LocalStorage, StorageAdapter};
// Import the stream helper - Purpose: Read an object piece by piece
use futures::TryStreamExt;
// Import the store types - Purpose: One interface for the three platforms
use object_store::{aws::AmazonS3Builder, azure::MicrosoftAzureBuilder, gcp::GoogleCloudStorageBuilder, path::Path as ObjectPath, ObjectStore, ObjectStoreExt};
// Import shared ownership - Purpose: Hand stores around
use std::sync::Arc;

// Define the trait called CloudStoreFactory - Purpose: Tests replace the real platforms with a simulated one
pub trait CloudStoreFactory {
    // Declare opening a store - Purpose: One bucket or container
    fn cloud_storage_open_store(&self, location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>>;
}

// Define the structure called EnvironmentStoreFactory - Purpose: Open real stores with each platform's standard credential search
struct EnvironmentStoreFactory;

// Define a function called cloud_storage_google_builder with no inputs - Purpose: Start from the environment and honor the standard emulator variable
fn cloud_storage_google_builder() -> GoogleCloudStorageBuilder {
    // Start from the environment - Purpose: Standard credential search
    let builder = GoogleCloudStorageBuilder::from_env();
    // Read the emulator variable - Purpose: The same one other Google libraries honor
    let host = std::env::var("STORAGE_EMULATOR_HOST").unwrap_or_default();
    // Conditional block: without an emulator use the builder as it is - Purpose: The real service
    if host.trim().is_empty() { return builder; }
    // Add the scheme when absent - Purpose: A bare host and port is allowed
    let base = if host.contains("://") { host.trim().to_string() } else { format!("http://{}", host.trim()) };
    // Build a fixed placeholder credential - Purpose: The write path asks for one even without signing; it is not a secret
    let placeholder = object_store::StaticCredentialProvider::new(object_store::gcp::GcpCredential { bearer: "local-emulator-placeholder".to_string() });
    // Point at the emulator without real credentials - Purpose: Nothing real is searched for or sent
    builder.with_base_url(&base).with_skip_signature(true).with_credentials(Arc::new(placeholder))
}

// Implement the factory for the real platforms - Purpose: One arm per platform
impl CloudStoreFactory for EnvironmentStoreFactory {
    // Define opening - Purpose: Choose the client by platform
    fn cloud_storage_open_store(&self, location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>> {
        // Define the error maker - Purpose: Library text is not copied because it could name a credential file
        let fail = |_| error_model_location(&format!("the store for the container {} could not be set up; check the standard credentials and settings", location.container));
        // Build by platform - Purpose: The only place vendor clients are named
        Ok(match location.platform {
            // Open Google Cloud Storage - Purpose: gs addresses
            LocationPlatform::GoogleCloud => Arc::new(cloud_storage_google_builder().with_bucket_name(&location.container).build().map_err(fail)?),
            // Open Amazon storage - Purpose: s3 addresses
            LocationPlatform::AmazonWebServices => Arc::new(AmazonS3Builder::from_env().with_bucket_name(&location.container).build().map_err(fail)?),
            // Open Azure storage - Purpose: abfss addresses
            LocationPlatform::MicrosoftAzure => {
                // Start with the container - Purpose: Always named
                let mut builder = MicrosoftAzureBuilder::from_env().with_container_name(&location.container);
                // Conditional block: an account in the address wins - Purpose: Otherwise the environment supplies it
                if !location.account.is_empty() { builder = builder.with_account(&location.account); }
                // Finish the store - Purpose: Same error handling
                Arc::new(builder.build().map_err(fail)?)
            }
            // Refuse local paths - Purpose: They never reach this factory
            LocationPlatform::Local => return Err(error_model_location("a local path was given to the cloud factory")),
        })
    }
}

// Define the structure called CloudStorage - Purpose: Local paths and the three cloud address forms behind one interface
pub struct CloudStorage {
    // Field holding the factory - Purpose: Open stores
    factory: Box<dyn CloudStoreFactory>,
    // Field holding the small runtime - Purpose: The store library is asynchronous
    runtime: tokio::runtime::Runtime,
}

// Implement the constructors and helpers - Purpose: Setup and address handling
impl CloudStorage {
    // Define a function called cloud_storage_new with a factory - Purpose: Build the adapter
    pub fn cloud_storage_new(factory: Box<dyn CloudStoreFactory>) -> Outcome<CloudStorage> {
        // Start the runtime - Purpose: One thread is enough
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|_| error_model_location("the runtime for cloud storage could not be started"))?;
        // Return the adapter - Purpose: Ready to use
        Ok(CloudStorage { factory, runtime })
    }

    // Define a function called cloud_storage_from_environment with no inputs - Purpose: The adapter the program uses
    pub fn cloud_storage_from_environment() -> Outcome<CloudStorage> {
        // Use the real factory - Purpose: Standard credentials
        CloudStorage::cloud_storage_new(Box::new(EnvironmentStoreFactory))
    }

    // Define a function called cloud_storage_target with a parsed location - Purpose: Open the store and form the object path
    fn cloud_storage_target(&self, parsed: &ParsedLocation) -> Outcome<(Arc<dyn ObjectStore>, ObjectPath)> {
        // Form the object path - Purpose: Refuse what the store cannot accept
        let path = ObjectPath::parse(&parsed.path).map_err(|_| error_model_location("the object path cannot be accepted by the store"))?;
        // Return both - Purpose: Ready for a request
        Ok((self.factory.cloud_storage_open_store(parsed)?, path))
    }
}

// Define a function called cloud_storage_fail with a verb, a location and a store error - Purpose: A short safe reason without library text
fn cloud_storage_fail(verb: &str, location: &str, error: object_store::Error) -> crate::error_model::GateError {
    // Choose the reason - Purpose: Never echo credentials or signed addresses
    let reason = match error { object_store::Error::NotFound { .. } => "the object was not found", object_store::Error::PermissionDenied { .. } | object_store::Error::Unauthenticated { .. } => "access was denied or credentials are missing", _ => "the store could not be reached or refused the request" };
    // Return the error - Purpose: Exit code three
    error_model_location(&format!("cannot {verb} {location}: {reason}"))
}

// Implement the interface - Purpose: Read and write anywhere
impl StorageAdapter for CloudStorage {
    // Define reading - Purpose: Stop as soon as the bound is passed
    fn storage_adapter_read_bytes(&self, location: &str, limit: usize) -> Outcome<Vec<u8>> {
        // Parse the location - Purpose: Choose local or cloud
        let parsed = location_parse(location)?;
        // Conditional block: local paths use the local form - Purpose: Same behaviour as the default build
        if parsed.platform == LocationPlatform::Local { return LocalStorage.storage_adapter_read_bytes(location, limit); }
        // Open the target - Purpose: Store and path
        let (store, path) = self.cloud_storage_target(&parsed)?;
        // Read piece by piece - Purpose: Never hold much more than the bound
        let read = self.runtime.block_on(async {
            // Ask for the object - Purpose: Get its stream
            let mut stream = store.get(&path).await?.into_stream();
            // Create the buffer - Purpose: Collect bytes
            let mut bytes: Vec<u8> = Vec::new();
            // Loop block: take pieces until the bound is passed - Purpose: Bounded memory
            while bytes.len() <= limit && let Some(piece) = stream.try_next().await? {
                // Keep at most one byte past the bound - Purpose: Enough to detect oversize
                bytes.extend_from_slice(&piece[..piece.len().min(limit + 1 - bytes.len())]);
            }
            // Return the bytes - Purpose: Leave the block
            Ok(bytes)
        });
        // Map failures - Purpose: Exit code three
        read.map_err(|error| cloud_storage_fail("read", location, error))
    }
    // Define writing - Purpose: Store the whole report
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Parse the location - Purpose: Choose local or cloud
        let parsed = location_parse(location)?;
        // Conditional block: local paths use the local form - Purpose: Same behaviour as the default build
        if parsed.platform == LocationPlatform::Local { return LocalStorage.storage_adapter_write_bytes(location, bytes); }
        // Open the target - Purpose: Store and path
        let (store, path) = self.cloud_storage_target(&parsed)?;
        // Put the object - Purpose: Map failures to exit code three
        self.runtime.block_on(store.put(&path, bytes.to_vec().into())).map(|_| ()).map_err(|error| cloud_storage_fail("write", location, error))
    }
}
