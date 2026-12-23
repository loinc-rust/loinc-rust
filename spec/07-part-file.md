# 07: Reading the Part file and primary Part links

LOINC releases describe each Part (`LP` code) in `AccessoryFiles/PartFile/Part.csv`,
and link each term to its primary Parts in
`AccessoryFiles/PartFile/LoincPartLink_Primary.csv`. A Part's code identifies it
even where two Parts share display text, which an axis text match (spec/06 rule 5)
cannot tell apart.

1. Both files follow spec/05 rules 1-3 and 6-9: RFC 4180 CSV in UTF-8, blank lines skipped, values trimmed, and each bad row is its own error naming its starting line (and column, where one applies), with reading continuing at the next row.
2. Columns are found by header name, so order and extra columns do not matter. A missing required column is an error, and so is a repeat of any column the reader uses (spec/05 rule 4).
3. `Part.csv` requires `PartNumber`, `PartTypeName`, `PartName`, and `Status`, and reads `PartDisplayName` when present. An empty optional value means absent.
4. `LoincPartLink_Primary.csv` requires `LoincNumber`, `PartNumber`, `PartTypeName`, `LinkTypeName`, and `Property`, and reads `LongCommonName`, `PartName`, and `PartCodeSystem` when present.
5. `PartNumber` must be a Part code: a prefixed code (spec/02) whose prefix is `LP`. Any other prefix is a row error that names the prefix found.
6. `LoincNumber` is a term code read with release-aware parsing (spec/01 rule 7).
7. Part type, name, status, link type, and property are open text, kept exactly as published (after trimming), so Part types beyond the six axes, such as `CLASS`, are kept.
8. A link keeps its term end (`LoincNumber`) and its Part end (`PartNumber`) distinct. Readers return rows in file order and do not merge or drop repeated rows: a term may link to many Parts, and a Part to many terms.
