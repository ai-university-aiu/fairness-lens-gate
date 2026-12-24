// Import the error helpers - Purpose: Report bad documents
use crate::error_model::{error_model_schema, Outcome};
// Import the deserialization tools - Purpose: Walk a document and watch its keys
use serde::de::{Deserialize, DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
// Import the JSON value - Purpose: The parsed result
use serde_json::Value;
// Import the ordered set - Purpose: Remember the keys of one object
use std::collections::BTreeSet;

// Define the structure called KeyWatcher - Purpose: A walker that fails on a repeated key and keeps nothing else
struct KeyWatcher;

// Implement seeding for the watcher - Purpose: Let it walk nested values
impl<'de> DeserializeSeed<'de> for KeyWatcher {
    // Declare that walking yields nothing - Purpose: Only the failure matters
    type Value = ();
    // Define the walk of one value - Purpose: Start the visit
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        // Visit whatever comes - Purpose: Objects, lists and plain values
        deserializer.deserialize_any(self)
    }
}

// Implement visiting for the watcher - Purpose: Say what to do for each kind of value
impl<'de> Visitor<'de> for KeyWatcher {
    // Declare that visiting yields nothing - Purpose: Only the failure matters
    type Value = ();
    // Define the expectation text - Purpose: Used in parser messages
    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        // Write the text - Purpose: Name what is accepted
        formatter.write_str("any JSON value")
    }
    // Define the visit of true or false - Purpose: Nothing to check
    fn visit_bool<E: Error>(self, _: bool) -> Result<(), E> { Ok(()) }
    // Define the visit of a signed number - Purpose: Nothing to check
    fn visit_i64<E: Error>(self, _: i64) -> Result<(), E> { Ok(()) }
    // Define the visit of an unsigned number - Purpose: Nothing to check
    fn visit_u64<E: Error>(self, _: u64) -> Result<(), E> { Ok(()) }
    // Define the visit of a decimal number - Purpose: Nothing to check
    fn visit_f64<E: Error>(self, _: f64) -> Result<(), E> { Ok(()) }
    // Define the visit of text - Purpose: Nothing to check
    fn visit_str<E: Error>(self, _: &str) -> Result<(), E> { Ok(()) }
    // Define the visit of null - Purpose: Nothing to check
    fn visit_unit<E: Error>(self) -> Result<(), E> { Ok(()) }
    // Define the visit of a list - Purpose: Walk every item
    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<(), A::Error> {
        // Loop block: walk each item - Purpose: Objects may hide inside lists
        while items.next_element_seed(KeyWatcher)?.is_some() {}
        // Return success - Purpose: No repeat found
        Ok(())
    }
    // Define the visit of an object - Purpose: Refuse a repeated decoded key
    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<(), A::Error> {
        // Create the key set - Purpose: One per object
        let mut seen = BTreeSet::new();
        // Loop block: check each key and walk its value - Purpose: Escaped spellings compare after decoding
        while let Some(key) = entries.next_key::<String>()? {
            // Conditional block: a second sighting is an error - Purpose: Two readers could see different values
            if !seen.insert(key.clone()) { return Err(A::Error::custom(format!("the key {key} is repeated in one object"))); }
            // Walk the value - Purpose: Check nested objects
            entries.next_value_seed(KeyWatcher)?;
        }
        // Return success - Purpose: No repeat found
        Ok(())
    }
}

// Define a function called strict_json_parse with a label and bytes - Purpose: Parse a document after refusing repeated keys
pub fn strict_json_parse(label: &str, bytes: &[u8]) -> Outcome<Value> {
    // Define the error maker - Purpose: Name the file that is wrong
    let fail = |error: serde_json::Error| error_model_schema(&format!("{label}: {error}"));
    // Start a parser for the walk - Purpose: The walk keeps no data
    let mut walker = serde_json::Deserializer::from_slice(bytes);
    // Walk the document - Purpose: Find repeats and syntax errors; nesting depth is bounded by the parser
    KeyWatcher.deserialize(&mut walker).map_err(fail)?;
    // Require the end of input - Purpose: Trailing text is refused
    walker.end().map_err(fail)?;
    // Parse into a value - Purpose: Numbers keep their written digits
    Value::deserialize(&mut serde_json::Deserializer::from_slice(bytes)).map_err(fail)
}
