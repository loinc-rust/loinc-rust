//! Text, TSV and JSON output (spec/11 rule 6).
use super::{class_type_name, escape_control, json};
use loinc_core::prelude::*;
use std::fmt::Write as _;
use std::io;

/// How to print terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Format {
    /// For people: a block per term (lookup) or one line per term.
    Text,
    /// Tab-separated values with a header row, for scripts and spreadsheets.
    Tsv,
    /// A JSON array of objects.
    Json,
}

/// The TSV columns, in order.
pub(super) const TSV_COLUMNS: [&str; 11] = [
    "LOINC_NUM",
    "STATUS",
    "CLASS",
    "CLASSTYPE",
    "COMPONENT",
    "PROPERTY",
    "TIME_ASPCT",
    "SYSTEM",
    "SCALE_TYP",
    "METHOD_TYP",
    "LONG_COMMON_NAME",
];

/// Emit one term at a time, including delimiters for empty results.
pub(super) fn render<'a>(
    terms: impl IntoIterator<Item = &'a LoincTerm>,
    format: Format,
    detailed: bool,
    emit: &mut dyn FnMut(&str) -> io::Result<()>,
) -> io::Result<()> {
    match format {
        Format::Json => emit("[")?,
        Format::Tsv => emit(&format!("{}\n", TSV_COLUMNS.join("\t")))?,
        Format::Text => {}
    }
    for (i, t) in terms.into_iter().enumerate() {
        match format {
            Format::Json => {
                if i != 0 {
                    emit(",")?;
                }
                emit(&term_json(t))?;
            }
            Format::Text if detailed => {
                if i != 0 {
                    emit("\n")?;
                }
                emit(&detail(t))?;
            }
            Format::Text => emit(&format!(
                "{:<10} {:<11} {}\n",
                t.code.to_string(),
                t.status.code(),
                escape_control(&t.long_common_name)
            ))?,
            Format::Tsv => {
                let code = t.code.to_string();
                let fields = [
                    code.as_str(),
                    t.status.code(),
                    &t.class,
                    t.class_type.code(),
                    &t.parts.component,
                    &t.parts.property,
                    &t.parts.time,
                    &t.parts.system,
                    t.parts.scale.code(),
                    t.parts.method.as_deref().unwrap_or(""),
                    &t.long_common_name,
                ];
                // A tab or line break inside a value would break the row,
                // and other control characters could control the terminal.
                let fields: Vec<String> = fields
                    .iter()
                    .map(|f| escape_control(&f.replace(['\t', '\n', '\r'], " ")))
                    .collect();
                emit(&fields.join("\t"))?;
                emit("\n")?;
            }
        }
    }
    if format == Format::Json {
        emit("]\n")?;
    }
    Ok(())
}

/// A term as a block of `label: value` lines.
fn detail(t: &LoincTerm) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{}  {}", t.code, escape_control(&t.long_common_name));
    let mut line = |label: &str, value: &str| {
        if !value.is_empty() {
            let _ = writeln!(out, "  {label:<22} {}", escape_control(value));
        }
    };
    line("fully specified name", &t.fully_specified_name());
    line("status", t.status.code());
    line(
        "class",
        &format!("{} ({})", t.class, class_type_name(t.class_type)),
    );
    for axis in Axis::ALL {
        line(axis.name(), t.parts.get(axis).unwrap_or(""));
    }
    line("short name", t.short_name.as_deref().unwrap_or(""));
    line("display name", t.display_name.as_deref().unwrap_or(""));
    line("consumer name", t.consumer_name.as_deref().unwrap_or(""));
    line(
        "example units",
        t.example_ucum_units.as_deref().unwrap_or(""),
    );
    line("order/observation", t.order_obs.as_deref().unwrap_or(""));
    line("synonyms", &t.related_names.join("; "));
    out
}

fn term_json(t: &LoincTerm) -> String {
    json::object(&[
        ("code", json::string(&t.code.to_string())),
        ("status", json::string(t.status.code())),
        ("class", json::string(&t.class)),
        ("class_type", json::string(t.class_type.code())),
        ("component", json::string(&t.parts.component)),
        ("property", json::string(&t.parts.property)),
        ("time", json::string(&t.parts.time)),
        ("system", json::string(&t.parts.system)),
        ("scale", json::string(t.parts.scale.code())),
        ("method", json::optional(t.parts.method.as_deref())),
        (
            "fully_specified_name",
            json::string(&t.fully_specified_name()),
        ),
        ("long_common_name", json::string(&t.long_common_name)),
        ("short_name", json::optional(t.short_name.as_deref())),
        ("display_name", json::optional(t.display_name.as_deref())),
        ("consumer_name", json::optional(t.consumer_name.as_deref())),
        (
            "example_ucum_units",
            json::optional(t.example_ucum_units.as_deref()),
        ),
        ("order_obs", json::optional(t.order_obs.as_deref())),
        (
            "related_names",
            json::strings(t.related_names.iter().map(String::as_str)),
        ),
    ])
}
