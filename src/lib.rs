// Declare the reading of arguments - Purpose: The front door of the program
pub mod command_line;
// Declare the optional cloud storage - Purpose: Only a build that asks for it carries cloud code
#[cfg(feature = "cloud_storage")]
// Declare the cloud storage module - Purpose: Reach gs, s3 and abfss locations
pub mod cloud_storage;
// Declare exact decimals - Purpose: Gaps are computed without binary rounding
pub mod decimal_number;
// Declare the errors - Purpose: One place maps failures to exit codes
pub mod error_model;
// Declare the decision core - Purpose: Pure judging with no input or output
pub mod gate_evaluation;
// Declare the location parser - Purpose: Tell local paths from cloud addresses
pub mod location;
// Declare the policy file - Purpose: What is required per model class
pub mod policy;
// Declare the report forms - Purpose: JSON and plain text
pub mod report_writer;
// Declare the metrics file - Purpose: The supplied numbers
pub mod slice_metrics;
// Declare the storage interface - Purpose: The only door to stored files
pub mod storage_adapter;
// Declare strict parsing - Purpose: Refuse oversized and repeated-key documents
pub mod strict_json;
