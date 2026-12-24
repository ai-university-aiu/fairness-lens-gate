// Import the errors - Purpose: Map failures to exit codes
use crate::error_model::{error_model_exit_code, error_model_schema, GateError, Outcome};
// Import the decision core - Purpose: Judge
use crate::gate_evaluation::{gate_evaluation_evaluate, LensOutcome};
// Import the policy reader - Purpose: Requirements
use crate::policy::policy_load;
// Import the report writers - Purpose: Output
use crate::report_writer::{report_writer_to_json, report_writer_to_text};
// Import the metrics reader - Purpose: Evidence
use crate::slice_metrics::slice_metrics_load;
// Import the storage interface - Purpose: Read and write anywhere
use crate::storage_adapter::StorageAdapter;
// Import the argument parser - Purpose: Read the command line
use clap::{Args, Parser, Subcommand};

// Define the constant called INPUT_LIMIT - Purpose: Each input file is at most eight mebibytes
pub const INPUT_LIMIT: usize = 8 * 1024 * 1024;

// Derive the argument reader - Purpose: Describe the program
#[derive(Parser)]
// Name the program and its help - Purpose: Shown with help
#[command(name = "fairness_lens_gate", version, about = "Fails when a required fairness lens or slice is missing, too small, over its limit, or in conflict. Passing is not proof of fairness.")]
// Define the structure called Arguments - Purpose: The whole command line
struct Arguments {
    // Mark the command choice - Purpose: One of two
    #[command(subcommand)]
    // Field holding the command - Purpose: What to do
    command: Command,
}

// Derive the command reader - Purpose: The two commands
#[derive(Subcommand)]
// Define the enumeration called Command - Purpose: check or explain
enum Command {
    /// Judge the supplied numbers and write a JSON report
    // Variant for check - Purpose: Machine form
    Check(Inputs),
    /// Judge the same way and write plain sentences
    // Variant for explain - Purpose: Human form
    Explain(Inputs),
}

// Derive the option reader - Purpose: Shared options
#[derive(Args)]
// Define the structure called Inputs - Purpose: Where to read and write
struct Inputs {
    /// Location of the metrics file
    // Mark as a long option - Purpose: --metrics
    #[arg(long)]
    // Field holding the metrics location - Purpose: The evidence
    metrics: String,
    /// Location of the policy file
    // Mark as a long option - Purpose: --policy
    #[arg(long)]
    // Field holding the policy location - Purpose: The requirements
    policy: String,
    /// Location to write to instead of standard output
    // Mark as a long option - Purpose: --output
    #[arg(long)]
    // Field holding the output location - Purpose: Optional
    output: Option<String>,
}

// Define the structure called CommandResult - Purpose: Everything a run produces, so tests need no process
pub struct CommandResult {
    // Field holding the exit code - Purpose: The contract
    pub exit_code: i32,
    // Field holding standard output - Purpose: The report
    pub standard_output: String,
    // Field holding standard error - Purpose: The messages
    pub standard_error: String,
}

// Define a function called command_line_judge with inputs, the form and the storage - Purpose: Read both files, judge, and deliver the report
fn command_line_judge(inputs: &Inputs, as_text: bool, storage: &dyn StorageAdapter) -> Outcome<(i32, String)> {
    // Conditional block: the output must not be an input - Purpose: Evidence is never overwritten by its own report
    if inputs.output.as_ref().is_some_and(|output| output == &inputs.metrics || output == &inputs.policy) { return Err(error_model_schema("the output location must differ from the input locations")); }
    // Define the bounded reader - Purpose: Oversize is a schema error
    let read = |location: &str| -> Outcome<Vec<u8>> {
        // Read at most one byte past the bound - Purpose: Detect oversize
        let bytes = storage.storage_adapter_read_bytes(location, INPUT_LIMIT)?;
        // Conditional block: refuse an oversized file - Purpose: Protect memory
        if bytes.len() > INPUT_LIMIT { return Err(error_model_schema(&format!("{location} is larger than {INPUT_LIMIT} bytes"))); }
        // Return the bytes - Purpose: Hand them on
        Ok(bytes)
    };
    // Read the policy - Purpose: Unreadable is exit code three
    let policy_bytes = read(&inputs.policy)?;
    // Read the metrics - Purpose: Unreadable is exit code three
    let metrics_bytes = read(&inputs.metrics)?;
    // Check the policy - Purpose: Bad is exit code two
    let classes = policy_load(&policy_bytes)?;
    // Check the metrics - Purpose: Bad is exit code two
    let numbers = slice_metrics_load(&metrics_bytes)?;
    // Choose the class policy - Purpose: An unknown class is never guessed
    let class = classes.get(&numbers.model_class).ok_or_else(|| error_model_schema(&format!("the policy has no model class named {}", numbers.model_class)))?;
    // Judge - Purpose: Pure decision
    let report = gate_evaluation_evaluate(class, &numbers);
    // Write in the chosen form - Purpose: Sentences or JSON
    let text = if as_text { report_writer_to_text(&report) } else { report_writer_to_json(&report) };
    // Choose the exit code - Purpose: One marks a finding
    let code = if report.outcome == LensOutcome::Passed { 0 } else { 1 };
    // Conditional block: write to a location when asked - Purpose: A failed write is exit code three
    if let Some(output) = &inputs.output {
        // Store the report - Purpose: At the named location
        storage.storage_adapter_write_bytes(output, text.as_bytes())?;
        // Return without standard output - Purpose: It was delivered
        return Ok((code, String::new()));
    }
    // Return the text - Purpose: For standard output
    Ok((code, text))
}

// Define a function called command_line_execute with arguments and storage - Purpose: Run one command and map every failure to its exit code
pub fn command_line_execute(arguments: &[String], storage: &dyn StorageAdapter) -> CommandResult {
    // Parse the arguments - Purpose: Usage errors and help come back as values
    let parsed = match Arguments::try_parse_from(arguments) {
        // Keep good arguments - Purpose: Continue
        Ok(parsed) => parsed,
        // Report a usage error or help - Purpose: Help and version are not errors
        Err(error) if error.use_stderr() => return CommandResult { exit_code: 2, standard_output: String::new(), standard_error: error.to_string() },
        // Print help or version - Purpose: Exit code zero
        Err(error) => return CommandResult { exit_code: 0, standard_output: error.to_string(), standard_error: String::new() },
    };
    // Run the chosen command - Purpose: The two differ only in the output form
    let judged = match &parsed.command { Command::Check(inputs) => command_line_judge(inputs, false, storage), Command::Explain(inputs) => command_line_judge(inputs, true, storage) };
    // Build the result - Purpose: A failure prints its message and no report
    match judged {
        // Deliver the report - Purpose: Zero or one
        Ok((exit_code, standard_output)) => CommandResult { exit_code, standard_output, standard_error: String::new() },
        // Deliver the failure - Purpose: Two or three
        Err(GateError { kind, message }) => CommandResult { exit_code: error_model_exit_code(kind), standard_output: String::new(), standard_error: format!("error: {}\n", message.replace(char::is_control, " ")) },
    }
}
