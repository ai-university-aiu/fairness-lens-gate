// Import the error helpers - Purpose: Report unusable locations
use crate::error_model::{error_model_location, Outcome};

// Derive the usual traits - Purpose: Allow comparing and printing
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the enumeration called LocationPlatform - Purpose: Name every place a file can live
pub enum LocationPlatform {
    // Variant for plain paths - Purpose: The open source path
    Local,
    // Variant for gs addresses - Purpose: Google Cloud Storage
    GoogleCloud,
    // Variant for s3 addresses - Purpose: Amazon storage
    AmazonWebServices,
    // Variant for abfss addresses - Purpose: Azure storage
    MicrosoftAzure,
}

// Derive the usual traits - Purpose: Allow comparing and printing
#[derive(Clone, Debug, PartialEq, Eq)]
// Define the structure called ParsedLocation - Purpose: A location split into its parts
pub struct ParsedLocation {
    // Field holding the platform - Purpose: Choose the adapter
    pub platform: LocationPlatform,
    // Field holding the bucket or container - Purpose: Empty for local paths
    pub container: String,
    // Field holding the Azure account when the address names it - Purpose: Otherwise empty
    pub account: String,
    // Field holding the object path or the local path - Purpose: What to read
    pub path: String,
}

// Define a function called location_parse with a text - Purpose: Decide which platform a location names and refuse anything ambiguous
pub fn location_parse(text: &str) -> Outcome<ParsedLocation> {
    // Define the error maker - Purpose: One clear message
    let fail = || error_model_location(&format!("the location {text} is not usable: a cloud address needs a plain bucket or container and an object path without empty or dotted parts"));
    // Conditional block: refuse an empty location - Purpose: Never guess
    if text.is_empty() { return Err(fail()); }
    // Loop block: try each cloud scheme - Purpose: Three address forms
    for (scheme, platform) in [("gs://", LocationPlatform::GoogleCloud), ("s3://", LocationPlatform::AmazonWebServices), ("abfss://", LocationPlatform::MicrosoftAzure)] {
        // Conditional block: this scheme matches - Purpose: Split the address
        if let Some(rest) = text.strip_prefix(scheme) {
            // Split the authority from the path - Purpose: The first slash divides them
            let (authority, path) = rest.split_once('/').ok_or_else(fail)?;
            // Start with no account - Purpose: Only Azure may name one
            let (mut container, mut account) = (authority, "");
            // Conditional block: the long Azure form names the account - Purpose: container at account host
            if platform == LocationPlatform::MicrosoftAzure && let Some((name, host)) = authority.split_once('@') {
                // Keep the container - Purpose: Before the at sign
                container = name;
                // Keep the account - Purpose: Before the standard host suffix
                account = host.strip_suffix(".dfs.core.windows.net").filter(|found| !found.is_empty() && !found.contains(['.', '@', ':'])).ok_or_else(fail)?;
            }
            // Conditional block: refuse odd containers and odd paths - Purpose: No user names, ports, climbing or encoded dots
            if container.is_empty() || container.contains(['@', ':', '\\']) || path.split('/').any(|part| part.is_empty() || part == "." || part == ".." || part.to_ascii_lowercase().contains("%2e")) { return Err(fail()); }
            // Return the cloud location - Purpose: Ready to open
            return Ok(ParsedLocation { platform, container: container.to_string(), account: account.to_string(), path: path.to_string() });
        }
    }
    // Return a local location - Purpose: Everything else is a path
    Ok(ParsedLocation { platform: LocationPlatform::Local, container: String::new(), account: String::new(), path: text.to_string() })
}
