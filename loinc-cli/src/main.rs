//! The `loinc` binary: collects the arguments, calls
//! [`loinc_cli::run_to`], prints the output or the error, and sets the exit status (spec/11
//! rule 3). All logic lives in the library, so it is tested without
//! spawning this binary.

#![forbid(unsafe_code)]

use std::io::{self, Write};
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
    let mut notes = String::new();
    let mut writer = io::BufWriter::new(io::stdout().lock());
    let (stdout, stderr, code) = match loinc_cli::run_to(&args, &mut notes, &mut writer) {
        Ok(()) => (String::new(), notes, loinc_cli::EXIT_OK),
        Err(loinc_cli::CliError::Output(e)) if e.kind() == io::ErrorKind::BrokenPipe => {
            return ExitCode::SUCCESS;
        }
        Err(error) => error.into_parts(),
    };
    let written = emit(&mut writer, &stdout);
    // Nothing is left to report a failed write to stderr on.
    let _ = io::stderr().lock().write_all(stderr.as_bytes());
    match written {
        Ok(()) => ExitCode::from(code),
        Err(e) => {
            let _ = writeln!(io::stderr(), "error: cannot write the output: {e}");
            ExitCode::from(loinc_cli::EXIT_FAILURE)
        }
    }
}

/// Write all of `text` and flush it. A closed pipe (`loinc ... | head`)
/// counts as success; any other failure is returned (spec/11 rule 4).
fn emit(out: &mut impl Write, text: &str) -> io::Result<()> {
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Err(e) if e.kind() != io::ErrorKind::BrokenPipe => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A writer whose every operation fails with one kind of error.
    struct Failing(io::ErrorKind);

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(self.0.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(self.0.into())
        }
    }

    #[test]
    fn only_a_closed_pipe_is_forgiven() {
        // spec/11 rule 4.
        let mut out = Vec::new();
        assert!(emit(&mut out, "x\n").is_ok());
        assert_eq!(out, b"x\n");
        assert!(emit(&mut Failing(io::ErrorKind::BrokenPipe), "x").is_ok());
        assert!(emit(&mut Failing(io::ErrorKind::StorageFull), "x").is_err());
        // A failure that only shows at flush time counts too.
        assert!(emit(&mut Failing(io::ErrorKind::StorageFull), "").is_err());
    }
}
