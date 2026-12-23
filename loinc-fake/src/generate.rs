//! Generating a whole fictional release (spec/10 rules 4-9).

use crate::codes::{term_codes, with_prefix};
use crate::error::FakeError;
use crate::rng::Rng;
use crate::vocabulary::{
    ANSWER_SETS, AnswerKind, AnswerSet, GROUPS, Group, Measure, system_phrase, system_short,
    time_phrase,
};
use loinc_core::{Axis, CodePrefix, LoincCode, LoincTerm, Parts, PrefixedCode, Status};
use std::collections::{BTreeMap, BTreeSet};

/// What to generate. Start from [`FakeOptions::default`] (or
/// [`FakeOptions::new`]) and change what you need; the struct is
/// `#[non_exhaustive]` so that new options are not breaking changes.
///
/// ```
/// use loinc_fake::FakeOptions;
///
/// let options = FakeOptions::new()
///     .with_seed(42)
///     .with_terms(500)
///     .with_answer_lists(12)
///     .with_method_percent(50)
///     .with_inactive_percent(0);
/// assert_eq!(options.terms, 500);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FakeOptions {
    /// The seed: the same options always generate the same release
    /// (spec/10 rule 1). Default `1`.
    pub seed: u64,
    /// How many terms (rows of `Loinc.csv`). Default `100`; at most
    /// [`crate::MAX_CODES`].
    pub terms: usize,
    /// How many enumerated answer lists (`LL` codes) to make. Ordinal terms
    /// are bound to a list that fits them (spec/10 rule 7). Default `8`;
    /// `0` makes no lists and no bindings.
    pub answer_lists: usize,
    /// The percentage of terms that name a method, where the component's
    /// group has methods. Default `30`.
    pub method_percent: u8,
    /// The percentage of terms that are not `ACTIVE`: they are spread
    /// evenly over `TRIAL`, `DISCOURAGED`, and `DEPRECATED`. Default `10`.
    pub inactive_percent: u8,
}

impl Default for FakeOptions {
    fn default() -> Self {
        Self {
            seed: 1,
            terms: 100,
            answer_lists: 8,
            method_percent: 30,
            inactive_percent: 10,
        }
    }
}

impl FakeOptions {
    /// The default options; the same as [`FakeOptions::default`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set [`Self::seed`].
    #[must_use]
    pub const fn with_seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// Set [`Self::terms`].
    #[must_use]
    pub const fn with_terms(mut self, terms: usize) -> Self {
        self.terms = terms;
        self
    }

    /// Set [`Self::answer_lists`].
    #[must_use]
    pub const fn with_answer_lists(mut self, answer_lists: usize) -> Self {
        self.answer_lists = answer_lists;
        self
    }

    /// Set [`Self::method_percent`]; values above 100 mean 100.
    #[must_use]
    pub const fn with_method_percent(mut self, percent: u8) -> Self {
        self.method_percent = percent;
        self
    }

    /// Set [`Self::inactive_percent`]; values above 100 mean 100.
    #[must_use]
    pub const fn with_inactive_percent(mut self, percent: u8) -> Self {
        self.inactive_percent = percent;
        self
    }
}

/// One generated Part (an `LP` code): a distinct value on one axis
/// (spec/10 rule 8). A row of `Part.csv`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FakePart {
    /// The Part's `LP` code.
    pub code: PrefixedCode,
    /// The axis the value belongs to.
    pub axis: Axis,
    /// The value, such as `Glucose` or `Qn`.
    pub name: String,
}

/// A term linked to one of its Parts. A row of
/// `LoincPartLink_Primary.csv`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FakePartLink {
    /// The term.
    pub term: LoincCode,
    /// The Part.
    pub part: PrefixedCode,
    /// The axis the Part fills for this term.
    pub axis: Axis,
}

/// One answer of a generated answer list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FakeAnswer {
    /// The answer's `LA` code. Lists that share an answer text share its
    /// code, as in LOINC.
    pub code: PrefixedCode,
    /// The answer text, such as `Positive`.
    pub text: String,
    /// The answer's 1-based position in its list.
    pub sequence: u32,
    /// The answer's score, for ordered rating lists.
    pub score: Option<u32>,
}

/// A generated enumerated answer list (an `LL` code).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FakeAnswerList {
    /// The list's `LL` code.
    pub code: PrefixedCode,
    /// The list's name: its answers joined by `|`, such as
    /// `Positive|Negative`.
    pub name: String,
    /// The answers, in sequence order.
    pub answers: Vec<FakeAnswer>,
}

/// A term bound to an answer list. A row of `LoincAnswerListLink.csv`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FakeAnswerLink {
    /// The term.
    pub term: LoincCode,
    /// The list.
    pub list: PrefixedCode,
    /// `NORMATIVE` or `EXAMPLE`.
    pub link_type: &'static str,
}

/// A whole fictional release: terms, Parts, answer lists, and the links
/// between them, all as plain values. See the crate documentation for how
/// to load it into the `loinc-core` types or write it as files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FakeRelease {
    /// The options that generated this release.
    pub options: FakeOptions,
    /// The terms, in code order.
    pub terms: Vec<LoincTerm>,
    /// The Parts, in code order (axis, then value).
    pub parts: Vec<FakePart>,
    /// Each term's links to its Parts: terms in code order, axes in
    /// fully-specified-name order.
    pub part_links: Vec<FakePartLink>,
    /// The answer lists, in code order.
    pub answer_lists: Vec<FakeAnswerList>,
    /// The term-to-list bindings, in term code order.
    pub answer_links: Vec<FakeAnswerLink>,
}

/// Generate a fictional release (spec/10).
///
/// ```
/// use loinc_fake::{generate, is_fictional, FakeOptions};
///
/// let release = generate(&FakeOptions::new().with_terms(20).with_seed(9))?;
/// assert_eq!(release.terms.len(), 20);
/// assert!(release.terms.iter().all(|t| is_fictional(t.code.item())));
///
/// // Deterministic: the same options give the same release.
/// assert_eq!(release, generate(&FakeOptions::new().with_terms(20).with_seed(9))?);
/// # Ok::<(), loinc_fake::FakeError>(())
/// ```
///
/// # Errors
///
/// [`FakeError::TooMany`] when more terms or answer lists are asked for
/// than [`crate::MAX_CODES`].
pub fn generate(options: &FakeOptions) -> Result<FakeRelease, FakeError> {
    let mut rng = Rng::new(options.seed);
    let codes = term_codes(&mut rng, options.terms)?;
    let answer_lists = answer_lists(&mut rng, options.answer_lists)?;
    let fitting = fitting_lists(&answer_lists);

    let (mut plain, mut with_method) = decks();
    let mut terms = Vec::with_capacity(codes.len());
    let mut answer_links = Vec::new();
    for code in codes {
        let deck = if rng.chance(options.method_percent) {
            &mut with_method
        } else {
            &mut plain
        };
        let draw = deck.draw(&mut rng);
        if let Some(link) = bind(&mut rng, code, draw.answers, &fitting) {
            answer_links.push(link);
        }
        terms.push(draw.into_term(&mut rng, code, options));
    }
    let (parts, part_links) = parts(&mut rng, &terms)?;
    Ok(FakeRelease {
        options: options.clone(),
        terms,
        parts,
        part_links,
        answer_lists: answer_lists.into_iter().map(|(list, _)| list).collect(),
        answer_links,
    })
}

/// One drawn term, before it gets a code and its names.
struct Draw {
    group: &'static Group,
    measure: &'static Measure,
    parts: Parts,
    answers: AnswerKind,
}

/// One combination of vocabulary values: everything a term's parts need.
#[derive(Clone, Copy)]
struct Shape {
    group: &'static Group,
    component: &'static str,
    system: &'static str,
    measure: &'static Measure,
    method: Option<&'static str>,
}

/// A shuffled deck of shapes, dealt one at a time and reshuffled when it
/// runs out. Dealing without replacement is what keeps fully specified
/// names distinct until every shape has been used (spec/10 rule 6).
struct Deck {
    shapes: Vec<Shape>,
    next: usize,
}

impl Deck {
    fn new(shapes: Vec<Shape>) -> Self {
        let next = shapes.len(); // shuffle before the first deal
        Self { shapes, next }
    }

    /// The next shape, as the parts of a term.
    fn draw(&mut self, rng: &mut Rng) -> Draw {
        if self.next >= self.shapes.len() {
            // Fisher-Yates: swap each position with a random earlier one.
            for i in (1..self.shapes.len()).rev() {
                // i < len, so i + 1 cannot overflow.
                if let Some(j) = i.checked_add(1).and_then(|n| rng.index(n)) {
                    self.shapes.swap(i, j);
                }
            }
            self.next = 0;
        }
        let shape = self
            .shapes
            .get(self.next)
            .copied()
            .unwrap_or(FALLBACK_SHAPE);
        // next < len here, so this cannot overflow; if it could, starting
        // over (a reshuffle on the next deal) would be the safe answer.
        self.next = self.next.checked_add(1).unwrap_or(0);
        Draw {
            group: shape.group,
            measure: shape.measure,
            parts: Parts {
                component: shape.component.to_owned(),
                property: shape.measure.property.to_owned(),
                time: shape.measure.time.to_owned(),
                system: shape.system.to_owned(),
                scale: shape.measure.scale,
                method: shape.method.map(str::to_owned),
            },
            answers: shape.measure.answers,
        }
    }
}

/// Every shape without a method, and every shape with one, as two decks.
/// A term draws from the second with probability `method_percent`.
fn decks() -> (Deck, Deck) {
    let mut plain = Vec::new();
    let mut with_method = Vec::new();
    for group in GROUPS {
        for &component in group.components {
            for &system in group.systems {
                for measure in group.measures {
                    let shape = Shape {
                        group,
                        component,
                        system,
                        measure,
                        method: None,
                    };
                    plain.push(shape);
                    for &method in group.methods {
                        with_method.push(Shape {
                            method: Some(method),
                            ..shape
                        });
                    }
                }
            }
        }
    }
    (Deck::new(plain), Deck::new(with_method))
}

/// Used only if a deck were empty, which the vocabulary tests rule out.
const FALLBACK_SHAPE: Shape = Shape {
    group: &GROUPS[0],
    component: "Glucose",
    system: "Ser/Plas",
    measure: &FALLBACK_MEASURE,
    method: None,
};

/// The measure [`FALLBACK_SHAPE`] uses.
const FALLBACK_MEASURE: Measure = Measure {
    property: "MCnc",
    phrase: Some("Mass/volume"),
    scale: loinc_core::Scale::Quantitative,
    time: "Pt",
    units: Some("mg/dL"),
    answers: AnswerKind::None,
};

impl Draw {
    /// Give the drawn parts a code, a status, and names built from the
    /// vocabulary (spec/10 rule 5).
    fn into_term(self, rng: &mut Rng, code: LoincCode, options: &FakeOptions) -> LoincTerm {
        let Self {
            group,
            measure,
            parts,
            ..
        } = self;
        let specimen = system_phrase(&parts.system);
        let timing = time_phrase(&parts.time);

        // e.g. "Glucose [Mass/volume] in Serum or Plasma by Test strip"
        let mut long_common_name = parts.component.clone();
        if let Some(phrase) = measure.phrase {
            long_common_name.push_str(" [");
            long_common_name.push_str(phrase);
            long_common_name.push(']');
        }
        if let Some(specimen) = specimen {
            long_common_name.push_str(" in ");
            if let Some(timing) = timing {
                long_common_name.push_str(timing);
                long_common_name.push(' ');
            }
            long_common_name.push_str(specimen);
        }
        if let Some(method) = &parts.method {
            long_common_name.push_str(" by ");
            long_common_name.push_str(method);
        }

        // e.g. "Glucose SerPl-mCnc"
        let mut property = parts.property.chars();
        let short_property: String = property
            .next()
            .map(|c| c.to_ascii_lowercase())
            .into_iter()
            .chain(property)
            .collect();
        let short_name = format!(
            "{} {}-{short_property}",
            parts.component,
            system_short(&parts.system)
        );

        let display_name = rng.chance(50).then(|| match specimen {
            Some(specimen) => format!("{} ({specimen})", parts.component),
            None => parts.component.clone(),
        });

        let status = if rng.chance(options.inactive_percent) {
            rng.pick(&[Status::Trial, Status::Discouraged, Status::Deprecated])
                .copied()
                .unwrap_or(Status::Trial)
        } else {
            Status::Active
        };

        let order_obs = if group.class_type == loinc_core::ClassType::Laboratory {
            rng.pick(&["Both", "Both", "Observation", "Order"]).copied()
        } else {
            Some("Observation")
        };

        // "Synthetic" marks every generated term, so a search for it finds
        // them all (spec/10 rule 2).
        let mut related_names = vec!["Synthetic".to_owned()];
        for word in [measure.phrase, specimen, timing, parts.method.as_deref()]
            .into_iter()
            .flatten()
        {
            if !related_names.iter().any(|w| w == word) {
                related_names.push(word.to_owned());
            }
        }

        LoincTerm {
            code,
            parts,
            class: group.class.to_owned(),
            class_type: group.class_type,
            status,
            long_common_name,
            short_name: Some(short_name),
            display_name,
            consumer_name: None,
            example_ucum_units: measure.units.map(str::to_owned),
            order_obs: order_obs.map(str::to_owned),
            related_names,
        }
    }
}

/// Make `count` answer lists, cycling through the answer set templates
/// (spec/10 rule 7). Each list keeps the kind of term it fits.
fn answer_lists(
    rng: &mut Rng,
    count: usize,
) -> Result<Vec<(FakeAnswerList, AnswerKind)>, FakeError> {
    let list_codes = with_prefix(rng, CodePrefix::AnswerList, count)?;
    let sets: Vec<(usize, &AnswerSet)> = (0..count)
        .filter_map(|i| {
            let round = i.checked_div(ANSWER_SETS.len())?;
            Some((round, ANSWER_SETS.get(i.checked_rem(ANSWER_SETS.len())?)?))
        })
        .collect();

    // One LA code per distinct answer text, shared by every list that uses it.
    let texts: BTreeSet<&str> = sets
        .iter()
        .flat_map(|(_, s)| s.answers.iter().copied())
        .collect();
    let answer_codes: BTreeMap<&str, PrefixedCode> = texts
        .iter()
        .copied()
        .zip(with_prefix(rng, CodePrefix::Answer, texts.len())?)
        .collect();

    let mut lists = Vec::with_capacity(count);
    for (code, (round, set)) in list_codes.into_iter().zip(sets) {
        let mut name = set.answers.join("|");
        if round > 0 {
            // Later rounds reuse a template; a suffix keeps names distinct.
            // Round n is the (n + 1)th use of the template.
            let nth = round.checked_add(1).unwrap_or(round);
            name = format!("{name} ({nth})");
        }
        let mut answers = Vec::with_capacity(set.answers.len());
        for ((position, sequence), text) in (0_u32..).zip(1_u32..).zip(set.answers) {
            let Some(&answer) = answer_codes.get(text) else {
                continue;
            };
            answers.push(FakeAnswer {
                code: answer,
                text: (*text).to_owned(),
                sequence,
                score: set.scored.then_some(position),
            });
        }
        lists.push((
            FakeAnswerList {
                code,
                name,
                answers,
            },
            set.kind,
        ));
    }
    Ok(lists)
}

/// The list codes of each answer kind, in list order, found once so that
/// binding a term does not scan every list.
fn fitting_lists(lists: &[(FakeAnswerList, AnswerKind)]) -> Vec<(AnswerKind, Vec<PrefixedCode>)> {
    let mut fitting: Vec<(AnswerKind, Vec<PrefixedCode>)> = Vec::new();
    for (list, kind) in lists {
        match fitting.iter_mut().find(|(k, _)| k == kind) {
            Some((_, codes)) => codes.push(list.code),
            None => fitting.push((*kind, vec![list.code])),
        }
    }
    fitting
}

/// Bind a term to a random list that fits it, if there is one.
fn bind(
    rng: &mut Rng,
    term: LoincCode,
    kind: AnswerKind,
    fitting: &[(AnswerKind, Vec<PrefixedCode>)],
) -> Option<FakeAnswerLink> {
    // No list is made for `AnswerKind::None`, so it never finds one.
    let (_, codes) = fitting.iter().find(|(k, _)| *k == kind)?;
    let list = *rng.pick(codes)?;
    let link_type = if rng.chance(75) {
        "NORMATIVE"
    } else {
        "EXAMPLE"
    };
    Some(FakeAnswerLink {
        term,
        list,
        link_type,
    })
}

/// One Part per distinct value on each axis, and every term's links to its
/// Parts (spec/10 rule 8).
fn parts(
    rng: &mut Rng,
    terms: &[LoincTerm],
) -> Result<(Vec<FakePart>, Vec<FakePartLink>), FakeError> {
    let values: BTreeSet<(Axis, &str)> = terms
        .iter()
        .flat_map(|t| {
            Axis::ALL
                .into_iter()
                .filter_map(|a| Some((a, t.parts.get(a)?)))
        })
        .collect();
    let codes: BTreeMap<(Axis, &str), PrefixedCode> = values
        .iter()
        .copied()
        .zip(with_prefix(rng, CodePrefix::Part, values.len())?)
        .collect();
    let parts = codes
        .iter()
        .map(|(&(axis, name), &code)| FakePart {
            code,
            axis,
            name: name.to_owned(),
        })
        .collect();
    let links = terms
        .iter()
        .flat_map(|t| {
            Axis::ALL.into_iter().filter_map(|axis| {
                let part = *codes.get(&(axis, t.parts.get(axis)?))?;
                Some(FakePartLink {
                    term: t.code,
                    part,
                    axis,
                })
            })
        })
        .collect();
    Ok((parts, links))
}

#[cfg(test)]
mod tests {
    use super::*;
    use loinc_core::Scale;

    fn release(options: &FakeOptions) -> FakeRelease {
        generate(options).unwrap()
    }

    #[test]
    fn deterministic_and_seed_sensitive() {
        let options = FakeOptions::new().with_terms(200);
        assert_eq!(release(&options), release(&options));
        assert_ne!(
            release(&options).terms,
            release(&options.clone().with_seed(2)).terms
        );
    }

    #[test]
    fn empty_release() {
        let empty = release(&FakeOptions::new().with_terms(0).with_answer_lists(0));
        assert!(empty.terms.is_empty() && empty.parts.is_empty() && empty.part_links.is_empty());
        assert!(empty.answer_lists.is_empty() && empty.answer_links.is_empty());
    }

    #[test]
    fn terms_are_ordered_well_formed_and_marked() {
        let r = release(&FakeOptions::new().with_terms(500).with_method_percent(100));
        assert!(r.terms.windows(2).all(|w| w[0].code < w[1].code));
        for t in &r.terms {
            assert!(crate::is_fictional(t.code.item()));
            assert_eq!(
                t.related_names.first().map(String::as_str),
                Some("Synthetic")
            );
            assert!(t.long_common_name.starts_with(&t.parts.component));
            let fsn = t.fully_specified_name();
            assert_eq!(Parts::parse_fully_specified_name(&fsn), Ok(t.parts.clone()));
            if let Some(method) = &t.parts.method {
                assert!(t.long_common_name.ends_with(&format!(" by {method}")));
            }
        }
    }

    #[test]
    fn names_follow_the_long_common_name_pattern() {
        let r = release(&FakeOptions::new().with_terms(2_000).with_method_percent(0));
        let glucose = r
            .terms
            .iter()
            .find(|t| t.fully_specified_name() == "Glucose:MCnc:Pt:Ser/Plas:Qn")
            .expect("a common combination appears in 2000 terms");
        assert_eq!(
            glucose.long_common_name,
            "Glucose [Mass/volume] in Serum or Plasma"
        );
        assert_eq!(glucose.short_name.as_deref(), Some("Glucose SerPl-mCnc"));
        assert_eq!(glucose.example_ucum_units.as_deref(), Some("mg/dL"));
        let urine = r.terms.iter().find(|t| t.parts.time == "24H").expect("24H");
        assert!(
            urine
                .long_common_name
                .ends_with("[Mass/time] in 24 hour Urine")
        );
        let vital = r
            .terms
            .iter()
            .find(|t| t.parts.component == "Body weight")
            .expect("vital");
        assert_eq!(vital.long_common_name, "Body weight");
    }

    #[test]
    fn fully_specified_names_are_unique_until_a_deck_runs_out() {
        // spec/10 rule 6: with no methods, every shape of the plain deck is
        // used once before any repeats.
        let (plain, _) = decks();
        let shapes = plain.shapes.len();
        let options = FakeOptions::new().with_method_percent(0);
        let r = release(&options.clone().with_terms(shapes));
        let names: BTreeSet<String> = r
            .terms
            .iter()
            .map(LoincTerm::fully_specified_name)
            .collect();
        assert_eq!(names.len(), shapes);
        let more = release(&options.with_terms(shapes + 1));
        let names: BTreeSet<String> = more
            .terms
            .iter()
            .map(LoincTerm::fully_specified_name)
            .collect();
        assert_eq!(names.len(), shapes, "the deck reshuffles and repeats");
        let (_, with_method) = decks();
        assert!(!with_method.shapes.is_empty());
    }

    #[test]
    fn percentages_are_respected_at_the_extremes() {
        let none = release(
            &FakeOptions::new()
                .with_terms(300)
                .with_inactive_percent(0)
                .with_method_percent(0),
        );
        assert!(
            none.terms
                .iter()
                .all(|t| t.status == Status::Active && t.parts.method.is_none())
        );
        let all = release(
            &FakeOptions::new()
                .with_terms(300)
                .with_inactive_percent(100),
        );
        assert!(all.terms.iter().all(|t| t.status != Status::Active));
        let statuses: BTreeSet<Status> = all.terms.iter().map(|t| t.status).collect();
        assert_eq!(statuses.len(), 3);
    }

    #[test]
    fn method_percent_100_gives_every_term_a_method() {
        let all = release(&FakeOptions::new().with_terms(300).with_method_percent(100));
        assert!(all.terms.iter().all(|t| t.parts.method.is_some()));
        assert!(
            all.terms
                .iter()
                .all(|t| t.related_names.contains(t.parts.method.as_ref().unwrap())),
            "the method is a synonym"
        );
    }

    #[test]
    fn a_bound_list_has_the_kind_of_answer_its_term_needs() {
        // spec/10 rule 7.
        let r = release(&FakeOptions::new().with_terms(1_000).with_answer_lists(12));
        let mut kinds = Vec::new();
        for link in &r.answer_links {
            let term = r.terms.iter().find(|t| t.code == link.term).unwrap();
            let list = r.answer_lists.iter().find(|l| l.code == link.list).unwrap();
            let set = ANSWER_SETS
                .iter()
                .find(|s| s.answers.iter().eq(list.answers.iter().map(|a| &a.text)))
                .unwrap();
            let fits = GROUPS
                .iter()
                .filter(|g| g.class == term.class)
                .filter(|g| g.components.contains(&term.parts.component.as_str()))
                .flat_map(|g| g.measures)
                .any(|m| m.property == term.parts.property && m.answers == set.kind);
            assert!(fits, "{} is bound to {}", term.long_common_name, list.name);
            if !kinds.contains(&set.kind) {
                kinds.push(set.kind);
            }
        }
        assert_eq!(kinds.len(), 3, "presence, severity, and frequency");
    }

    #[test]
    fn answer_lists_fit_ordinal_terms_only() {
        // spec/10 rule 7.
        let r = release(&FakeOptions::new().with_terms(400).with_answer_lists(13));
        assert_eq!(r.answer_lists.len(), 13);
        assert!(r.answer_lists.windows(2).all(|w| w[0].code < w[1].code));
        let names: BTreeSet<&str> = r.answer_lists.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names.len(), 13, "names are distinct");
        let first = r.answer_lists.first().unwrap();
        assert_eq!(first.name, "Positive|Negative");
        assert_eq!(
            first.answers.iter().map(|a| a.sequence).collect::<Vec<_>>(),
            [1, 2]
        );
        assert!(!r.answer_links.is_empty());
        for link in &r.answer_links {
            let term = r.terms.iter().find(|t| t.code == link.term).unwrap();
            assert_eq!(term.parts.scale, Scale::Ordinal);
            assert!(r.answer_lists.iter().any(|l| l.code == link.list));
        }
        // Lists that share an answer text share its LA code.
        let positive: BTreeSet<PrefixedCode> = r
            .answer_lists
            .iter()
            .flat_map(|l| &l.answers)
            .filter(|a| a.text == "Positive")
            .map(|a| a.code)
            .collect();
        assert_eq!(positive.len(), 1);
        let none = release(&FakeOptions::new().with_terms(100).with_answer_lists(0));
        assert!(none.answer_lists.is_empty() && none.answer_links.is_empty());
    }

    #[test]
    fn every_axis_value_has_one_part_and_every_term_links_to_its_parts() {
        // spec/10 rule 8.
        let r = release(&FakeOptions::new().with_terms(300));
        let mut values = BTreeSet::new();
        for p in &r.parts {
            assert_eq!(p.code.prefix(), CodePrefix::Part);
            assert!(
                values.insert((p.axis, p.name.as_str())),
                "one Part per value"
            );
        }
        for t in &r.terms {
            let links: Vec<&FakePartLink> =
                r.part_links.iter().filter(|l| l.term == t.code).collect();
            let expected = if t.parts.method.is_some() { 6 } else { 5 };
            assert_eq!(links.len(), expected);
            for link in links {
                let part = r.parts.iter().find(|p| p.code == link.part).unwrap();
                assert_eq!(Some(part.name.as_str()), t.parts.get(link.axis));
            }
        }
    }

    #[test]
    fn too_many_is_an_error_not_a_panic() {
        let max = crate::MAX_CODES;
        assert!(matches!(
            generate(&FakeOptions::new().with_terms(max + 1)),
            Err(FakeError::TooMany {
                what: "term codes",
                ..
            })
        ));
        assert!(matches!(
            generate(&FakeOptions::new().with_terms(1).with_answer_lists(max + 1)),
            Err(FakeError::TooMany {
                what: "LL codes",
                ..
            })
        ));
    }
}
