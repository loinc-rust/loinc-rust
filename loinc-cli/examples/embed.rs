//! Call the `loinc` command line from Rust, the way its tests do: build an
//! argument list, call `loinc_cli::run`, and get the output as a string.
//!
//! ```sh
//! cargo run -p loinc-cli --example embed
//! ```

#![forbid(unsafe_code)]

use loinc_cli::{CliError, run};

fn loinc(args: &[&str]) -> Result<String, CliError> {
    let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    run(&args)
}

fn main() -> Result<(), CliError> {
    print!("{}", loinc(&["check-digit", "8480", "2345"])?);
    print!("{}", loinc(&["code", "LP14082-9"])?);

    // A failure keeps its report: here, the valid line and the invalid one.
    match loinc(&["code", "8480-6", "8480-5"]) {
        Ok(_) => {}
        Err(error) => {
            let (stdout, stderr, status) = error.into_parts();
            print!("{stdout}");
            eprint!("{stderr}");
            println!("(exit status {status})");
        }
    }

    // Generate a fictional release, then query it.
    let dir = std::env::temp_dir().join(format!("loinc-cli-embed-{}", std::process::id()));
    let dir_text = dir.display().to_string();
    print!(
        "{}",
        loinc(&["random", "release", &dir_text, "--terms", "500", "--force"])?
    );
    print!("{}", loinc(&["stats", &dir_text])?);
    print!(
        "{}",
        loinc(&["search", &dir_text, "glucose", "--limit", "3"])?
    );
    std::fs::remove_dir_all(&dir).map_err(|source| CliError::Io { path: dir, source })?;
    Ok(())
}
