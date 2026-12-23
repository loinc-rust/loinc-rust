//! Turning a [`FakeRelease`] into release files and `loinc-core` values
//! (spec/10 rule 9).

use crate::generate::FakeRelease;
use loinc_core::{AnswerIndex, AnswerIndexError, Axis, LoincStore, PartIndex, PartIndexError};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Where `Loinc.csv` goes in a release directory, as in a LOINC download.
pub const LOINC_TABLE_PATH: &str = "LoincTable/Loinc.csv";
/// Where `Part.csv` goes in a release directory.
pub const PART_PATH: &str = "AccessoryFiles/PartFile/Part.csv";
/// Where `LoincPartLink_Primary.csv` goes in a release directory.
pub const PART_LINK_PATH: &str = "AccessoryFiles/PartFile/LoincPartLink_Primary.csv";
/// Where `AnswerList.csv` goes in a release directory.
pub const ANSWER_LIST_PATH: &str = "AccessoryFiles/AnswerFile/AnswerList.csv";
/// Where `LoincAnswerListLink.csv` goes in a release directory.
pub const ANSWER_LINK_PATH: &str = "AccessoryFiles/AnswerFile/LoincAnswerListLink.csv";
/// The note that marks a directory as synthetic (spec/10 rule 2).
pub const README_PATH: &str = "README.txt";

/// Every file [`FakeRelease::write_release`] writes, in the order it
/// writes them.
pub const RELEASE_FILES: [&str; 6] = [
    LOINC_TABLE_PATH,
    PART_PATH,
    PART_LINK_PATH,
    ANSWER_LIST_PATH,
    ANSWER_LINK_PATH,
    README_PATH,
];

/// The `Loinc.csv` columns written: the required columns, then the
/// optional ones, as `loinc_core::table` lists them (spec/05 rules 4-5).
const LOINC_COLUMNS: [&str; 17] = [
    "LOINC_NUM",
    "COMPONENT",
    "PROPERTY",
    "TIME_ASPCT",
    "SYSTEM",
    "SCALE_TYP",
    "METHOD_TYP",
    "CLASS",
    "CLASSTYPE",
    "STATUS",
    "LONG_COMMON_NAME",
    "SHORTNAME",
    "DisplayName",
    "CONSUMER_NAME",
    "EXAMPLE_UCUM_UNITS",
    "ORDER_OBS",
    "RELATEDNAMES2",
];

/// A CSV document under construction: every field quoted, `"` doubled,
/// `\n` line endings (spec/05 rules 1-2).
struct Csv(String);

impl Csv {
    fn new(header: &[&str]) -> Self {
        let mut csv = Self(String::new());
        csv.row(header.iter().copied());
        csv
    }

    fn row<'a>(&mut self, fields: impl IntoIterator<Item = &'a str>) {
        for (i, field) in fields.into_iter().enumerate() {
            if i > 0 {
                self.0.push(',');
            }
            self.0.push('"');
            for c in field.chars() {
                if c == '"' {
                    self.0.push('"');
                }
                self.0.push(c);
            }
            self.0.push('"');
        }
        self.0.push('\n');
    }
}

/// An optional value as a field: empty when absent (spec/05 rule 5).
fn opt(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("")
}

/// The `PartTypeName` for an axis, as LOINC's Part file spells it.
const fn part_type(axis: Axis) -> &'static str {
    match axis {
        Axis::Component => "COMPONENT",
        Axis::Property => "PROPERTY",
        Axis::Time => "TIME",
        Axis::System => "SYSTEM",
        Axis::Scale => "SCALE",
        Axis::Method => "METHOD",
    }
}

impl FakeRelease {
    /// The terms as a `Loinc.csv` table that [`loinc_core::LoincTableReader`]
    /// and [`LoincStore::from_reader`] read back unchanged.
    ///
    /// ```
    /// use loinc_fake::{generate, FakeOptions};
    /// use loinc_core::LoincStore;
    ///
    /// let release = generate(&FakeOptions::new().with_terms(5))?;
    /// let csv = release.loinc_table_csv();
    /// assert!(csv.starts_with("\"LOINC_NUM\",\"COMPONENT\""));
    /// let store = LoincStore::from_reader(csv.as_bytes())?;
    /// assert_eq!(store.len(), 5);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn loinc_table_csv(&self) -> String {
        let mut csv = Csv::new(&LOINC_COLUMNS);
        for t in &self.terms {
            let code = t.code.to_string();
            let related = t.related_names.join("; ");
            csv.row([
                code.as_str(),
                &t.parts.component,
                &t.parts.property,
                &t.parts.time,
                &t.parts.system,
                t.parts.scale.code(),
                opt(&t.parts.method),
                &t.class,
                t.class_type.code(),
                t.status.code(),
                &t.long_common_name,
                opt(&t.short_name),
                opt(&t.display_name),
                opt(&t.consumer_name),
                opt(&t.example_ucum_units),
                opt(&t.order_obs),
                &related,
            ]);
        }
        csv.0
    }

    /// The Parts as `Part.csv` (spec/07 rule 3).
    #[must_use]
    pub fn part_csv(&self) -> String {
        let mut csv = Csv::new(&[
            "PartNumber",
            "PartTypeName",
            "PartName",
            "PartDisplayName",
            "Status",
        ]);
        for p in &self.parts {
            let code = p.code.to_string();
            csv.row([code.as_str(), part_type(p.axis), &p.name, &p.name, "ACTIVE"]);
        }
        csv.0
    }

    /// The term-to-Part links as `LoincPartLink_Primary.csv`
    /// (spec/07 rule 4).
    #[must_use]
    pub fn part_link_csv(&self) -> String {
        let mut csv = Csv::new(&[
            "LoincNumber",
            "LongCommonName",
            "PartNumber",
            "PartName",
            "PartCodeSystem",
            "PartTypeName",
            "LinkTypeName",
            "Property",
        ]);
        for link in &self.part_links {
            let term = self.terms.binary_search_by_key(&link.term, |t| t.code).ok();
            let term = term.and_then(|i| self.terms.get(i));
            let name = term.map_or("", |t| t.long_common_name.as_str());
            let part_name = term.and_then(|t| t.parts.get(link.axis)).unwrap_or("");
            let (code, part) = (link.term.to_string(), link.part.to_string());
            let property = format!("http://loinc.org/property/{}", link.axis.column());
            csv.row([
                code.as_str(),
                name,
                &part,
                part_name,
                "http://loinc.org",
                part_type(link.axis),
                "Primary",
                &property,
            ]);
        }
        csv.0
    }

    /// The answer lists as `AnswerList.csv`: one row per answer, every list
    /// enumerated (`ExtDefinedYN` is `N`) (spec/09 rule 2).
    #[must_use]
    pub fn answer_list_csv(&self) -> String {
        let mut csv = Csv::new(&[
            "AnswerListId",
            "AnswerListName",
            "AnswerListOID",
            "ExtDefinedYN",
            "ExtDefinedAnswerListCodeSystem",
            "ExtDefinedAnswerListLink",
            "AnswerStringId",
            "LocalAnswerCode",
            "SequenceNumber",
            "DisplayText",
            "Score",
        ]);
        for list in &self.answer_lists {
            let list_code = list.code.to_string();
            for a in &list.answers {
                let (code, sequence) = (a.code.to_string(), a.sequence.to_string());
                let score = a.score.map_or_else(String::new, |s| s.to_string());
                csv.row([
                    list_code.as_str(),
                    &list.name,
                    "",
                    "N",
                    "",
                    "",
                    &code,
                    "",
                    &sequence,
                    &a.text,
                    &score,
                ]);
            }
        }
        csv.0
    }

    /// The term-to-list bindings as `LoincAnswerListLink.csv`
    /// (spec/09 rule 5).
    #[must_use]
    pub fn answer_link_csv(&self) -> String {
        let mut csv = Csv::new(&[
            "LoincNumber",
            "LongCommonName",
            "AnswerListId",
            "AnswerListName",
            "AnswerListLinkType",
            "ApplicableContext",
        ]);
        for link in &self.answer_links {
            let term = self.terms.binary_search_by_key(&link.term, |t| t.code).ok();
            let name = term
                .and_then(|i| self.terms.get(i))
                .map_or("", |t| t.long_common_name.as_str());
            // Lists are in code order, as terms are.
            let list_name = self
                .answer_lists
                .binary_search_by_key(&link.list, |l| l.code)
                .ok()
                .and_then(|i| self.answer_lists.get(i))
                .map_or("", |l| l.name.as_str());
            let (code, list) = (link.term.to_string(), link.list.to_string());
            csv.row([code.as_str(), name, &list, list_name, link.link_type, ""]);
        }
        csv.0
    }

    /// The terms in a [`LoincStore`], with no files involved.
    ///
    /// ```
    /// use loinc_fake::{generate, FakeOptions};
    ///
    /// let release = generate(&FakeOptions::new().with_terms(50))?;
    /// let store = release.store();
    /// assert_eq!(store.len(), 50);
    /// // Every generated term carries the "Synthetic" synonym (spec/10 rule 2).
    /// assert_eq!(store.search("synthetic").len(), 50);
    /// # Ok::<(), loinc_fake::FakeError>(())
    /// ```
    #[must_use]
    pub fn store(&self) -> LoincStore {
        self.terms.iter().cloned().collect()
    }

    /// The Parts and links in a [`PartIndex`], read through the same
    /// readers a real release goes through.
    ///
    /// ```
    /// use loinc_fake::{generate, FakeOptions};
    ///
    /// let release = generate(&FakeOptions::new().with_terms(50))?;
    /// let index = release.part_index()?;
    /// let store = release.store();
    /// let part = &release.parts[0];
    /// assert!(!index.terms(&store, part.code).is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// None for a generated release; the `Result` is the reader's.
    pub fn part_index(&self) -> Result<PartIndex, PartIndexError> {
        PartIndex::from_readers(self.part_csv().as_bytes(), self.part_link_csv().as_bytes())
    }

    /// The answer lists and bindings in an [`AnswerIndex`].
    ///
    /// ```
    /// use loinc_fake::{generate, FakeOptions};
    ///
    /// let release = generate(&FakeOptions::new().with_terms(200))?;
    /// let index = release.answer_index()?;
    /// let link = &release.answer_links[0];
    /// let list = index.answer_list(link.term, None).ok_or("bound")?;
    /// assert!(list.answers().len() >= 2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// None for a generated release; the `Result` is the reader's.
    pub fn answer_index(&self) -> Result<AnswerIndex, AnswerIndexError> {
        AnswerIndex::from_readers(
            self.answer_list_csv().as_bytes(),
            self.answer_link_csv().as_bytes(),
        )
    }

    /// The text of `README.txt`, which says the directory is synthetic and
    /// how to make it again.
    #[must_use]
    pub fn readme(&self) -> String {
        let o = &self.options;
        format!(
            "SYNTHETIC LOINC-SHAPED DATA. NOT LOINC CONTENT.\n\n\
             This directory was generated by the loinc-fake crate. Every code,\n\
             name, and part combination in it is fictional: item numbers are in\n\
             9000000..=9999999, which LOINC has never assigned, and every term\n\
             carries the synonym \"Synthetic\". Do not use it for patient care.\n\n\
             Terms: {terms}\nParts: {parts}\nAnswer lists: {lists}\n\n\
             Make it again with:\n\n    \
             loinc fake release <DIR> --seed {seed} --terms {terms} --answer-lists {lists} \
             --method-percent {method} --inactive-percent {inactive}\n\n\
             LOINC® is a registered United States trademark of Regenstrief Institute, Inc.\n",
            terms = self.terms.len(),
            parts = self.parts.len(),
            lists = self.answer_lists.len(),
            seed = o.seed,
            // The library takes values above 100 to mean 100; the CLI
            // rejects them.
            method = o.method_percent.min(100),
            inactive = o.inactive_percent.min(100),
        )
    }

    /// Write the release as a directory laid out like a LOINC download
    /// (see [`RELEASE_FILES`]), creating directories as needed and
    /// replacing files already there. Returns the paths written.
    ///
    /// ```
    /// use loinc_fake::{generate, FakeOptions, LOINC_TABLE_PATH};
    ///
    /// let dir = std::env::temp_dir().join(format!("loinc-fake-doc-{}", std::process::id()));
    /// let release = generate(&FakeOptions::new().with_terms(10))?;
    /// let written = release.write_release(&dir)?;
    /// assert_eq!(written.len(), 6);
    /// assert!(dir.join(LOINC_TABLE_PATH).is_file());
    /// # std::fs::remove_dir_all(&dir)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Any I/O error creating a directory or writing a file.
    pub fn write_release(&self, dir: &Path) -> io::Result<Vec<PathBuf>> {
        let contents = [
            self.loinc_table_csv(),
            self.part_csv(),
            self.part_link_csv(),
            self.answer_list_csv(),
            self.answer_link_csv(),
            self.readme(),
        ];
        let mut written = Vec::with_capacity(RELEASE_FILES.len());
        for (relative, text) in RELEASE_FILES.iter().zip(contents) {
            let path = dir.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, text)?;
            written.push(path);
        }
        Ok(written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FakeOptions, generate};
    use loinc_core::table::{OPTIONAL_COLUMNS, REQUIRED_COLUMNS};

    #[test]
    fn columns_match_what_the_reader_reads() {
        let expected: Vec<&str> = REQUIRED_COLUMNS
            .iter()
            .chain(&OPTIONAL_COLUMNS)
            .copied()
            .collect();
        assert_eq!(LOINC_COLUMNS.as_slice(), expected.as_slice());
    }

    #[test]
    fn csv_quotes_every_field() {
        let mut csv = Csv::new(&["a", "b"]);
        csv.row(["say \"hi\"", "x,y"]);
        assert_eq!(csv.0, "\"a\",\"b\"\n\"say \"\"hi\"\"\",\"x,y\"\n");
    }

    #[test]
    fn tables_round_trip_through_the_readers() {
        // spec/10 rule 9.
        let release = generate(&FakeOptions::new().with_terms(300)).unwrap();
        let store = LoincStore::from_reader(release.loinc_table_csv().as_bytes()).unwrap();
        assert_eq!(store, release.store());
        let parts = release.part_index().unwrap();
        assert_eq!(parts.len(), release.parts.len());
        for t in &release.terms {
            let expected = if t.parts.method.is_some() { 6 } else { 5 };
            assert_eq!(parts.parts_of(t.code).len(), expected);
        }
        let answers = release.answer_index().unwrap();
        assert_eq!(answers.len(), release.answer_lists.len());
        for link in &release.answer_links {
            let list = answers.answer_list(link.term, None).unwrap();
            assert_eq!(list.code, link.list);
        }
    }

    #[test]
    fn part_types_are_spelled_as_loinc_spells_them() {
        // spec/07 rule 3, spec/10 rule 9.
        assert_eq!(
            Axis::ALL.map(part_type),
            ["COMPONENT", "PROPERTY", "TIME", "SYSTEM", "SCALE", "METHOD"]
        );
    }

    #[test]
    fn readme_marks_the_data_as_synthetic() {
        let release = generate(&FakeOptions::new().with_terms(3).with_seed(77)).unwrap();
        let readme = release.readme();
        assert!(readme.starts_with("SYNTHETIC"));
        assert!(readme.contains("--seed 77 --terms 3"));
    }

    #[test]
    fn readme_command_keeps_percentages_in_the_accepted_range() {
        // spec/10 rule 2.
        let options = FakeOptions::new()
            .with_terms(3)
            .with_method_percent(200)
            .with_inactive_percent(101);
        let readme = generate(&options).unwrap().readme();
        assert!(readme.contains("--method-percent 100 --inactive-percent 100"));
    }

    #[test]
    fn writes_every_file() {
        let dir = std::env::temp_dir().join(format!("loinc-fake-unit-{}", std::process::id()));
        let release = generate(&FakeOptions::new().with_terms(20)).unwrap();
        let written = release.write_release(&dir).unwrap();
        assert_eq!(written.len(), RELEASE_FILES.len());
        for (path, relative) in written.iter().zip(RELEASE_FILES) {
            assert_eq!(path, &dir.join(relative));
            assert!(path.is_file());
        }
        let table = fs::read_to_string(dir.join(LOINC_TABLE_PATH)).unwrap();
        assert_eq!(table, release.loinc_table_csv());
        fs::remove_dir_all(&dir).unwrap();
    }
}
