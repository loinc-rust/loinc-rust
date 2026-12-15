# 05: Reading `Loinc.csv`

1. The file is RFC 4180 CSV in UTF-8. A leading byte order mark is skipped, and `\n` and `\r\n` line endings are both accepted.
2. A quoted field may contain commas, `""` (one quote), and line breaks. A `"` inside an unquoted field, or text after a closing quote, is an error.
3. Skip empty physical lines outside quoted fields, including before the header. A line containing `""` is a record with one empty field. If there are only blank lines, the header is missing.
4. The first record is the header. Columns are found by name, so order and extra columns do not matter. Required: `LOINC_NUM`, `COMPONENT`, `PROPERTY`, `TIME_ASPCT`, `SYSTEM`, `SCALE_TYP`, `METHOD_TYP`, `CLASS`, `CLASSTYPE`, `STATUS`, `LONG_COMMON_NAME`.
5. Optional, read when present: `SHORTNAME`, `DisplayName`, `CONSUMER_NAME`, `EXAMPLE_UCUM_UNITS`, `ORDER_OBS`, `RELATEDNAMES2`. An empty value means absent.
6. Values are trimmed of surrounding whitespace.
7. `LOINC_NUM` is parsed with release-aware parsing (spec/01 rule 7), so a listed exception loads under its published spelling and any other check-digit mismatch is a row error.
8. Every row error names the row's starting line, plus the column where one applies. Each bad row produces its own error, and reading continues with the next row.
