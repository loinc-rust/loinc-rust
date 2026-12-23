//! The word lists generated terms are built from (spec/10 rule 5).
//!
//! The vocabulary is generic laboratory and clinical language (analyte
//! names, specimen names, and the LOINC property and scale abbreviations),
//! combined at random. It is not copied from the LOINC table: a generated
//! term's code, names, and part combination are fictional, even where they
//! read like real ones.

use loinc_core::{ClassType, Scale};

/// Which kind of answer list fits a measure (spec/10 rule 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AnswerKind {
    /// No answer list: quantitative, nominal, or narrative results.
    None,
    /// Presence or absence, such as Positive / Negative.
    Presence,
    /// An ordered severity rating.
    Severity,
    /// An ordered frequency rating.
    Frequency,
}

/// One way to measure a component: its property, scale, timing, and units.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Measure {
    /// The `PROPERTY` value, such as `MCnc`.
    pub property: &'static str,
    /// The bracketed phrase in the long common name, such as
    /// `Mass/volume`; `None` leaves the brackets out.
    pub phrase: Option<&'static str>,
    /// The `SCALE_TYP` value.
    pub scale: Scale,
    /// The `TIME_ASPCT` value, such as `Pt` or `24H`.
    pub time: &'static str,
    /// The `EXAMPLE_UCUM_UNITS` value, if any.
    pub units: Option<&'static str>,
    /// Which answer lists fit results of this measure.
    pub answers: AnswerKind,
}

/// Components that share a class, specimens, measures, and methods.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Group {
    /// The `CLASS` value.
    pub class: &'static str,
    /// The `CLASSTYPE` value.
    pub class_type: ClassType,
    /// `COMPONENT` values.
    pub components: &'static [&'static str],
    /// `SYSTEM` values.
    pub systems: &'static [&'static str],
    /// Ways each component can be measured.
    pub measures: &'static [Measure],
    /// `METHOD_TYP` values; empty for groups that never name a method.
    pub methods: &'static [&'static str],
}

const fn qn(
    property: &'static str,
    phrase: &'static str,
    time: &'static str,
    units: &'static str,
) -> Measure {
    Measure {
        property,
        phrase: Some(phrase),
        scale: Scale::Quantitative,
        time,
        units: Some(units),
        answers: AnswerKind::None,
    }
}

/// A presence/absence (ordinal) measure: `PrThr`, `Ord`.
const PRESENCE: Measure = Measure {
    property: "PrThr",
    phrase: Some("Presence"),
    scale: Scale::Ordinal,
    time: "Pt",
    units: None,
    answers: AnswerKind::Presence,
};

/// A vital sign with no bracketed phrase, such as body weight.
const fn vital(property: &'static str, units: &'static str) -> Measure {
    Measure {
        property,
        phrase: None,
        scale: Scale::Quantitative,
        time: "Pt",
        units: Some(units),
        answers: AnswerKind::None,
    }
}

/// A survey finding with an ordered answer list.
const fn finding(answers: AnswerKind) -> Measure {
    Measure {
        property: "Find",
        phrase: None,
        scale: Scale::Ordinal,
        time: "Pt",
        units: None,
        answers,
    }
}

/// Every group of components. Generation picks a component uniformly
/// across all groups, so larger groups appear more often.
pub(crate) const GROUPS: &[Group] = &[
    Group {
        class: "CHEM",
        class_type: ClassType::Laboratory,
        components: &[
            "Albumin",
            "Bilirubin",
            "Calcium",
            "Chloride",
            "Cholesterol",
            "Creatinine",
            "Glucose",
            "Iron",
            "Lactate",
            "Magnesium",
            "Phosphate",
            "Potassium",
            "Protein",
            "Sodium",
            "Triglyceride",
            "Urea nitrogen",
        ],
        systems: &["Ser/Plas", "Bld", "CSF"],
        measures: &[
            qn("MCnc", "Mass/volume", "Pt", "mg/dL"),
            qn("SCnc", "Moles/volume", "Pt", "mmol/L"),
        ],
        methods: &[],
    },
    Group {
        class: "CHEM",
        class_type: ClassType::Laboratory,
        components: &[
            "Alanine aminotransferase",
            "Alkaline phosphatase",
            "Amylase",
            "Aspartate aminotransferase",
            "Creatine kinase",
            "Lactate dehydrogenase",
            "Lipase",
        ],
        systems: &["Ser/Plas"],
        measures: &[qn("CCnc", "Enzymatic activity/volume", "Pt", "U/L")],
        methods: &["Enzymatic assay"],
    },
    Group {
        class: "CHEM",
        class_type: ClassType::Laboratory,
        components: &["Calcium", "Creatinine", "Glucose", "Protein"],
        systems: &["Urine"],
        measures: &[qn("MRat", "Mass/time", "24H", "mg/(24.h)")],
        methods: &[],
    },
    Group {
        class: "HEM/BC",
        class_type: ClassType::Laboratory,
        components: &[
            "Basophils",
            "Eosinophils",
            "Erythrocytes",
            "Leukocytes",
            "Lymphocytes",
            "Monocytes",
            "Neutrophils",
            "Platelets",
            "Reticulocytes",
        ],
        systems: &["Bld"],
        measures: &[qn("NCnc", "#/volume", "Pt", "10*3/uL")],
        methods: &["Automated count", "Manual count"],
    },
    Group {
        class: "UA",
        class_type: ClassType::Laboratory,
        components: &[
            "Bilirubin",
            "Glucose",
            "Hemoglobin",
            "Ketones",
            "Leukocyte esterase",
            "Nitrite",
            "Protein",
        ],
        systems: &["Urine"],
        measures: &[PRESENCE],
        methods: &["Test strip"],
    },
    Group {
        class: "MICRO",
        class_type: ClassType::Laboratory,
        components: &[
            "Influenza virus A RNA",
            "Influenza virus B RNA",
            "Norovirus RNA",
            "Respiratory syncytial virus RNA",
            "Streptococcus pyogenes Ag",
        ],
        systems: &["Nph", "Throat", "Stool", "Respiratory"],
        measures: &[PRESENCE],
        methods: &["NAA with probe detection", "Immunoassay"],
    },
    Group {
        class: "MICRO",
        class_type: ClassType::Laboratory,
        components: &["Bacteria identified", "Fungus identified"],
        systems: &["XXX", "Urine", "Throat", "Wound"],
        measures: &[Measure {
            property: "Prid",
            phrase: Some("Identifier"),
            scale: Scale::Nominal,
            time: "Pt",
            units: None,
            answers: AnswerKind::None,
        }],
        methods: &["Culture", "Organism specific culture"],
    },
    Group {
        class: "SERO",
        class_type: ClassType::Laboratory,
        components: &[
            "Hepatitis B virus surface Ab",
            "Measles virus IgG Ab",
            "Rubella virus IgG Ab",
            "Varicella zoster virus IgG Ab",
        ],
        systems: &["Ser"],
        measures: &[qn("ACnc", "Units/volume", "Pt", "[IU]/mL"), PRESENCE],
        methods: &["Immunoassay"],
    },
    Group {
        class: "VITALS",
        class_type: ClassType::Clinical,
        components: &["Body weight"],
        systems: &["^Patient"],
        measures: &[vital("Mass", "kg")],
        methods: &["Measured", "Stated"],
    },
    Group {
        class: "VITALS",
        class_type: ClassType::Clinical,
        components: &["Body height"],
        systems: &["^Patient"],
        measures: &[vital("Len", "cm")],
        methods: &["Measured", "Stated"],
    },
    Group {
        class: "VITALS",
        class_type: ClassType::Clinical,
        components: &["Body temperature"],
        systems: &["^Patient"],
        measures: &[vital("Temp", "Cel")],
        methods: &["Oral", "Tympanic membrane"],
    },
    Group {
        class: "VITALS",
        class_type: ClassType::Clinical,
        components: &["Heart rate", "Respiratory rate"],
        systems: &["^Patient"],
        measures: &[vital("NRat", "/min")],
        methods: &[],
    },
    Group {
        class: "CLINICAL",
        class_type: ClassType::Clinical,
        components: &[
            "Assessment and plan",
            "History of present illness",
            "Physical findings",
        ],
        systems: &["^Patient"],
        measures: &[Measure {
            property: "Find",
            phrase: None,
            scale: Scale::Narrative,
            time: "Pt",
            units: None,
            answers: AnswerKind::None,
        }],
        methods: &[],
    },
    Group {
        class: "SURVEY",
        class_type: ClassType::Surveys,
        components: &[
            "Fatigue severity",
            "Pain severity",
            "Shortness of breath severity",
        ],
        systems: &["^Patient"],
        measures: &[finding(AnswerKind::Severity)],
        methods: &[],
    },
    Group {
        class: "SURVEY",
        class_type: ClassType::Surveys,
        components: &[
            "Difficulty sleeping",
            "Loss of appetite",
            "Missed medication doses",
        ],
        systems: &["^Patient"],
        measures: &[finding(AnswerKind::Frequency)],
        methods: &[],
    },
];

/// The words for a `SYSTEM` value in a long common name; `None` for a
/// patient-level observation, whose name needs no specimen.
pub(crate) fn system_phrase(system: &str) -> Option<&'static str> {
    Some(match system {
        "Ser/Plas" => "Serum or Plasma",
        "Bld" => "Blood",
        "CSF" => "Cerebral spinal fluid",
        "Urine" => "Urine",
        "Nph" => "Nasopharynx",
        "Throat" => "Throat",
        "Stool" => "Stool",
        "Respiratory" => "Respiratory specimen",
        "Ser" => "Serum",
        "Wound" => "Wound",
        "XXX" => "Specimen",
        _ => return None,
    })
}

/// The abbreviation for a `SYSTEM` value in a short name.
pub(crate) fn system_short(system: &str) -> &str {
    match system {
        "Ser/Plas" => "SerPl",
        "Urine" => "Ur",
        "Respiratory" => "Resp",
        other => other,
    }
}

/// The words a `TIME_ASPCT` value puts before the specimen, such as
/// `24 hour`; `None` for a point in time.
pub(crate) fn time_phrase(time: &str) -> Option<&'static str> {
    match time {
        "24H" => Some("24 hour"),
        _ => None,
    }
}

/// An enumerated answer list template.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AnswerSet {
    /// Which measures it fits.
    pub kind: AnswerKind,
    /// The answers, in sequence order.
    pub answers: &'static [&'static str],
    /// Whether answers carry a score (their zero-based position).
    pub scored: bool,
}

/// Every answer list template, in the order lists are made from them.
pub(crate) const ANSWER_SETS: &[AnswerSet] = &[
    AnswerSet {
        kind: AnswerKind::Presence,
        answers: &["Positive", "Negative"],
        scored: false,
    },
    AnswerSet {
        kind: AnswerKind::Severity,
        answers: &["None", "Mild", "Moderate", "Severe"],
        scored: true,
    },
    AnswerSet {
        kind: AnswerKind::Frequency,
        answers: &["Never", "Rarely", "Sometimes", "Often", "Always"],
        scored: true,
    },
    AnswerSet {
        kind: AnswerKind::Presence,
        answers: &["Detected", "Not detected", "Inconclusive"],
        scored: false,
    },
    AnswerSet {
        kind: AnswerKind::Presence,
        answers: &["Present", "Absent"],
        scored: false,
    },
    AnswerSet {
        kind: AnswerKind::Severity,
        answers: &[
            "Not at all",
            "A little bit",
            "Somewhat",
            "Quite a bit",
            "Very much",
        ],
        scored: true,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_group_is_usable() {
        for group in GROUPS {
            assert!(!group.components.is_empty(), "{}", group.class);
            assert!(!group.systems.is_empty(), "{}", group.class);
            assert!(!group.measures.is_empty(), "{}", group.class);
            for system in group.systems {
                // Only patient-level observations go without a specimen phrase.
                assert_eq!(system_phrase(system).is_none(), *system == "^Patient");
            }
            for value in group
                .components
                .iter()
                .chain(group.systems)
                .chain(group.methods)
            {
                // A ':' would make the fully specified name ambiguous (spec/03 rule 5).
                assert!(!value.contains(':') && !value.trim().is_empty(), "{value}");
            }
        }
    }

    #[test]
    fn every_ordinal_measure_has_a_fitting_answer_set() {
        for measure in GROUPS.iter().flat_map(|g| g.measures) {
            if measure.answers != AnswerKind::None {
                assert_eq!(measure.scale, Scale::Ordinal);
                assert!(ANSWER_SETS.iter().any(|set| set.kind == measure.answers));
            }
        }
        assert!(ANSWER_SETS.iter().all(|set| set.answers.len() >= 2));
    }

    #[test]
    fn measure_shorthands() {
        let mass = qn("MCnc", "Mass/volume", "Pt", "mg/dL");
        assert_eq!(
            (mass.phrase, mass.units),
            (Some("Mass/volume"), Some("mg/dL"))
        );
        assert_eq!(
            (mass.scale, mass.answers),
            (Scale::Quantitative, AnswerKind::None)
        );
        let weight = vital("Mass", "kg");
        assert_eq!((weight.phrase, weight.time), (None, "Pt"));
        assert_eq!(weight.answers, AnswerKind::None);
        let pain = finding(AnswerKind::Severity);
        assert_eq!((pain.property, pain.scale), ("Find", Scale::Ordinal));
        assert_eq!((pain.units, pain.answers), (None, AnswerKind::Severity));
    }

    #[test]
    fn phrases() {
        assert_eq!(system_short("Ser/Plas"), "SerPl");
        assert_eq!(system_short("Bld"), "Bld");
        assert_eq!(time_phrase("24H"), Some("24 hour"));
        assert_eq!(time_phrase("Pt"), None);
    }
}
