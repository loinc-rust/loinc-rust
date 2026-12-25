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
/// returns their paths.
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
    /// The writer stages the six files under `.loinc-staging` and publishes
    /// the main table last. Concurrent release writers are refused. On error
    /// it attempts to restore replaced files. If recovery fails or the process
    /// is interrupted, inspect the staging directory for `old-*` backups
    /// before retrying. Readers can observe individual file changes.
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
        self.publish(dir, true)
    }

    /// Write a release to an absent or empty directory (spec/10 rule 11).
    /// Unlike [`Self::write_release`], never replace an existing file.
    ///
    /// # Errors
    ///
    /// Returns an I/O error for a nonempty or busy directory or a failed write.
    pub fn write_new_release(&self, dir: &Path) -> io::Result<Vec<PathBuf>> {
        self.publish(dir, false)
    }

    fn publish(&self, dir: &Path, replace: bool) -> io::Result<Vec<PathBuf>> {
        fs::create_dir_all(dir)?;
        // Exclusive creation serializes writers, including two using --force.
        // Never reuse a staging directory left behind by an interrupted run.
        let stage = dir.join(".loinc-staging");
        fs::create_dir(&stage).map_err(|e| at(&stage, e))?;
        let mut files = Vec::new();
        let result = self
            .stage(dir, &stage, replace, &mut files)
            .and_then(|()| install(&mut files, replace));
        finish(&stage, &files, result)?;
        Ok(files.into_iter().map(|f| f.path).collect())
    }

    fn stage(
        &self,
        dir: &Path,
        stage: &Path,
        replace: bool,
        files: &mut Vec<Output>,
    ) -> io::Result<()> {
        if !replace {
            for entry in fs::read_dir(dir)? {
                if entry?.path() != stage {
                    return Err(io::ErrorKind::DirectoryNotEmpty.into());
                }
            }
        }
        let renderers: [fn(&Self) -> String; 6] = [
            Self::loinc_table_csv,
            Self::part_csv,
            Self::part_link_csv,
            Self::answer_list_csv,
            Self::answer_link_csv,
            Self::readme,
        ];
        for (relative, render) in RELEASE_FILES.into_iter().zip(renderers) {
            let path = dir.join(relative);
            let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
            let staged = stage.join(name);
            fs::write(&staged, render(self)).map_err(|e| at(&path, e))?;
            files.push(Output {
                backup: stage.join(format!("old-{}", name.to_string_lossy())),
                path,
                staged,
                saved: false,
                created: false,
            });
        }
        Ok(())
    }
}

fn at(path: &Path, error: io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}

/// Track only changes made by this writer, so rollback leaves other files alone.
struct Output {
    path: PathBuf,
    staged: PathBuf,
    backup: PathBuf,
    saved: bool,
    created: bool,
}

fn install(files: &mut [Output], replace: bool) -> io::Result<()> {
    for file in files.iter() {
        if let Some(parent) = file.path.parent() {
            fs::create_dir_all(parent).map_err(|e| at(parent, e))?;
        }
        if file.path.try_exists().map_err(|e| at(&file.path, e))? && !file.path.is_file() {
            return Err(at(&file.path, io::ErrorKind::InvalidInput.into()));
        }
    }
    // Reserve every name before publishing any contents. Backups stay on
    // the same filesystem, alongside the staged data.
    for file in files.iter_mut() {
        if replace && file.path.try_exists().map_err(|e| at(&file.path, e))? {
            fs::rename(&file.path, &file.backup).map_err(|e| at(&file.path, e))?;
            file.saved = true;
        } else {
            fs::File::create_new(&file.path).map_err(|e| at(&file.path, e))?;
            file.created = true;
        }
    }
    // Publish the main table last, after all accessories.
    for file in files.iter().rev() {
        fs::rename(&file.staged, &file.path).map_err(|e| at(&file.path, e))?;
    }
    Ok(())
}

// Only discard the backup directory after a successful commit or recovery.
fn finish(stage: &Path, files: &[Output], result: io::Result<()>) -> io::Result<()> {
    if let Err(ref error) = result
        && let Err(recovery) = rollback(files)
    {
        return Err(io::Error::other(format!(
            "{error}. Recovery failed ({recovery}). Check backups in {}",
            stage.display()
        )));
    }
    fs::remove_dir_all(stage).map_err(|e| at(stage, e))?;
    result
}

fn rollback(files: &[Output]) -> io::Result<()> {
    let mut result = Ok(());
    for file in files.iter().rev() {
        let restore = if file.saved {
            fs::rename(&file.backup, &file.path)
        } else if file.created {
            fs::remove_file(&file.path)
        } else {
            continue;
        };
        if let Err(e) = restore {
            result = Err(at(&file.path, e));
        }
    }
    result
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
    fn exclusive_release_reservations_and_rollback() {
        // spec/10 rule 11. Interleave another writer after the empty check.
        let dir = std::env::temp_dir().join(format!("loinc-reserve-{}", std::process::id()));
        let stage = dir.join(".loinc-staging");
        fs::create_dir_all(&stage).unwrap();
        let release = generate(&FakeOptions::new().with_terms(1)).unwrap();
        assert!(release.write_release(&dir).is_err(), "busy");
        let mut files = Vec::new();
        release.stage(&dir, &stage, false, &mut files).unwrap();
        let competitor = dir.join(README_PATH);
        fs::write(&competitor, "other writer").unwrap();
        assert_eq!(
            install(&mut files, false).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        rollback(&files).unwrap();
        assert_eq!(fs::read_to_string(&competitor).unwrap(), "other writer");
        assert!(!dir.join(LOINC_TABLE_PATH).exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn failed_publication_restores_old_files_and_removes_new_ones() {
        // spec/10 rule 11. Remove the last staged file to force a late failure.
        let dir = std::env::temp_dir().join(format!("loinc-recover-{}", std::process::id()));
        let stage = dir.join(".loinc-staging");
        fs::create_dir_all(&stage).unwrap();
        let release = generate(&FakeOptions::new().with_terms(1)).unwrap();
        let mut files = Vec::new();
        release.stage(&dir, &stage, true, &mut files).unwrap();
        let readme = dir.join(README_PATH);
        fs::write(&readme, "previous").unwrap();
        fs::remove_file(&files[0].staged).unwrap();
        assert!(install(&mut files, true).is_err());
        assert_ne!(fs::read_to_string(&readme).unwrap(), "previous");
        rollback(&files).unwrap();
        assert_eq!(fs::read_to_string(&readme).unwrap(), "previous");
        assert!(!dir.join(PART_PATH).exists());
        assert!(!dir.join(LOINC_TABLE_PATH).exists());
        fs::create_dir(dir.join(PART_PATH)).unwrap();
        assert!(release.write_new_release(&dir).is_err());
        assert!(
            install(&mut files, true)
                .unwrap_err()
                .to_string()
                .contains("Part.csv")
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn failed_recovery_keeps_the_backup_and_reports_its_location() {
        // spec/10 rule 11. A directory blocks the restore rename.
        let dir = std::env::temp_dir().join(format!("loinc-backup-{}", std::process::id()));
        let stage = dir.join(".loinc-staging");
        fs::create_dir_all(&stage).unwrap();
        let file = Output {
            path: dir.join(README_PATH),
            staged: stage.join(README_PATH),
            backup: stage.join("old-README.txt"),
            saved: true,
            created: false,
        };
        fs::write(&file.backup, "keep this").unwrap();
        fs::create_dir(&file.path).unwrap();
        let error = finish(
            &stage,
            std::slice::from_ref(&file),
            Err(io::Error::other("write failed")),
        )
        .unwrap_err();
        let message = error.to_string();
        assert!(message.contains("write failed"));
        assert!(message.contains(&stage.display().to_string()));
        assert_eq!(fs::read_to_string(file.backup).unwrap(), "keep this");
        fs::remove_dir_all(dir).unwrap();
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
