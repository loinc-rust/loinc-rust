# 02: Prefixed codes

1. Prefixes: `LP` part, `LA` answer, `LL` answer list, `LG` group.
2. Syntax: prefix, item number (spec/01 rules 2-3), hyphen, one digit.
3. Parsing checks syntax and preserves the supplied digit, even on a checksum mismatch. This also applies to the accessory-file readers.
4. `PrefixedCode::has_valid_check_digit()` checks the supplied digit against the prefix and item number together. It does not establish membership in a release. Starting at the rightmost item digit and continuing through both letters, number positions from 1. For each character let `n` be its ASCII value minus 48. Odd positions contribute `2n - 9 × floor(n / 5)` and even positions contribute `n`. Sum the contributions and take the same mod-10 complement as in spec/01 rule 4.
5. Codes order by prefix (in rule 1 order: LP, LA, LL, LG), then item number, then check digit, so codes sharing a prefix order numerically, not by text.
6. Building a code from a prefix and an item number (`PrefixedCode::from_item`) checks the item range (spec/01 rule 2: 1 to 9,999,999) and computes the rule 4 digit, so a built code always passes `has_valid_check_digit()`.

[LOINC Users' Guide Appendix C.2](https://loinc.org/kb/users-guide/calculating-mod-10-check-digits/calculating-the-check-digit-for-loinc-parts-answers-and-other-identifiers-with-characters)
specifies the [OpenMRS algorithm](https://openmrs.atlassian.net/wiki/spaces/docs/pages/25475698/Check%2BDigit%2BAlgorithm).
Published examples for rule 4 include [LP14082-9](https://loinc.org/605-6),
[LA6576-8 and LL360-9](https://loinc.org/98960-8), and
[LG10990-6](https://loinc.org/LG10990-6).
