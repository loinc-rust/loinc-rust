//! The `loinc` binary: collects the arguments, calls [`loinc_cli::run`],
//! prints the output or the error, and sets the exit status (spec/11
//! rule 3). All logic lives in the library, so it is tested without
//! spawning this binary.

#![forbid(unsafe_code)]

use std::io::Write as _;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = Vec::new();
    for (position, arg) in (1_usize..).zip(std::env::args_os().skip(1)) {
        match arg.into_string() {
            Ok(arg) => args.push(arg),
            Err(_) => {
                eprintln!("error: argument {position} is not valid UTF-8");
                return ExitCode::from(loinc_cli::EXIT_USAGE);
            }
        }
    }
    let (stdout, stderr, code) = match loinc_cli::run(&args) {
        Ok(output) => (output, String::new(), loinc_cli::EXIT_OK),
        Err(error) => error.into_parts(),
    };
    // A closed pipe (`loinc ... | head`) is not worth a panic or a message.
    let _ = std::io::stdout().lock().write_all(stdout.as_bytes());
    if !stderr.is_empty() {
        let _ = std::io::stderr().lock().write_all(stderr.as_bytes());
    }
    ExitCode::from(code)
}
