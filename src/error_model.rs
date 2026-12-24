// Derive the usual traits for the error kinds - Purpose: Allow comparing and printing
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the enumeration called ErrorKind - Purpose: Name the failure families that have their own exit codes
pub enum ErrorKind {
    // Variant for bad configuration or schema - Purpose: Exit code two
    Schema,
    // Variant for unreadable input or location - Purpose: Exit code three
    Location,
}

// Derive the usual traits for an error - Purpose: Allow comparing and printing
#[derive(Clone, Debug, PartialEq, Eq)]
// Define the structure called GateError - Purpose: A kind plus a message a person can act on
pub struct GateError {
    // Field holding the kind - Purpose: Choose the exit code
    pub kind: ErrorKind,
    // Field holding the message - Purpose: Say what went wrong
    pub message: String,
}

// Define the type called Outcome - Purpose: Every fallible function returns this shape
pub type Outcome<T> = Result<T, GateError>;

// Define a function called error_model_schema with a message - Purpose: Build a configuration or schema error
pub fn error_model_schema(message: &str) -> GateError {
    // Return the error - Purpose: Carry the message with the schema kind
    GateError { kind: ErrorKind::Schema, message: message.to_string() }
}

// Define a function called error_model_location with a message - Purpose: Build an unreadable location error
pub fn error_model_location(message: &str) -> GateError {
    // Return the error - Purpose: Carry the message with the location kind
    GateError { kind: ErrorKind::Location, message: message.to_string() }
}

// Define a function called error_model_exit_code with a kind - Purpose: Map a kind to the command line contract
pub fn error_model_exit_code(kind: ErrorKind) -> i32 {
    // Choose by kind - Purpose: Two is schema and three is location
    match kind {
        // Schema errors give two - Purpose: Follow the contract
        ErrorKind::Schema => 2,
        // Location errors give three - Purpose: Follow the contract
        ErrorKind::Location => 3,
    }
}
