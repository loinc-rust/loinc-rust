# 10: Fictional data

`loinc-fake` (published as `loinc-random` up to 0.3.2) generates LOINC-shaped data for tests, demos, benchmarks, and
anyone without a LOINC account. The data is shaped like LOINC but is not
LOINC content, and nothing about it is clinically meaningful.

1. Output is a pure function of the options, seed included. The generator is a seeded xorshift64* (`Rng`) with a fixed known sequence: the same options give the same output on every platform, in every process, and in every release. A change to the sequence or to how it is consumed is a deliberate, changelogged decision. `Rng` is not for anything security-sensitive.
2. Generated data is recognisably fictional. Every item number (term, `LP`, `LA`, `LL`, `LG`) is in `9000000..=9999999`, which LOINC has never assigned. Every term carries the synonym `Synthetic` in `RELATEDNAMES2`. A written release directory includes a `README.txt` that says the data is synthetic and how to regenerate it, with a command `loinc` accepts.
3. Generation never panics. Asking for more distinct codes of one kind than the fictional range holds (1,000,000) is a `FakeError::TooMany` naming what was asked for.
4. Codes of one kind are distinct and ascending, and each has the check digit spec/01 rule 4 or spec/02 rule 4 computes, so strict parsing accepts it and `has_valid_check_digit()` is true. No generated term code is a published exception (spec/01 rule 7).
5. A term's parts come from a built-in vocabulary of generic laboratory and clinical language, in groups whose components, systems, properties, scales, timings, units, and methods fit together. No part value contains `:`, so the fully specified name parses back into the same parts (spec/03 rule 5). Its long common name follows the pattern `Component [Property phrase] in [Timing] Specimen by Method`, leaving out what does not apply.
6. Fully specified names are distinct until every vocabulary combination of the kind drawn (with or without a method) has been used once; only then do they repeat.
7. Answer lists are enumerated (`ExtDefinedYN` `N`), made from built-in answer sets taken in order, with distinct names. Lists that share an answer text share its `LA` code. Only ordinal terms whose measure has a fitting kind of answer (presence, severity, frequency) are bound, each to one fitting list, `NORMATIVE` or `EXAMPLE`, with no context.
8. Each distinct value on each axis is one Part with an `LP` code, and every term links to the Part for each axis it has a value on, with link type `Primary`.
9. Every file a release writes reads back through the `loinc-core` readers with no row errors: the table loads into a store equal to the generated terms, and the Part and answer indexes build. A release directory uses the layout of a LOINC download: `LoincTable/Loinc.csv`, `AccessoryFiles/PartFile/{Part.csv,LoincPartLink_Primary.csv}`, `AccessoryFiles/AnswerFile/{AnswerList.csv,LoincAnswerListLink.csv}`.
10. The seed varies the codes less as more are asked for, because they are drawn from equal slices of the range. Above 500,000 codes of one kind each slice holds one number, so the codes are consecutive from `9000000` whatever the seed.
