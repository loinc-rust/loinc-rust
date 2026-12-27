# 05: Reading `Loinc.csv`

1. The file is RFC 4180 CSV in UTF-8. A leading byte order mark is skipped, and `\n` and `\r\n` line endings are both accepted.
2. A quoted field may contain commas, `""` (one quote), and line breaks. A `"` inside an unquoted field, or text after a closing quote, is an error.
3. Skip empty physical lines outside quoted fields, including before the header. A line containing `""` is a record with one empty field. If there are only blank lines, the header is missing.
4. The first record is the header. Columns are found by name, so order and extra columns do not matter. Required: `LOINC_NUM`, `COMPONENT`, `PROPERTY`, `TIME_ASPCT`, `SYSTEM`, `SCALE_TYP`, `METHOD_TYP`, `CLASS`, `CLASSTYPE`, `STATUS`, `LONG_COMMON_NAME`. A header that repeats a required or optional column is an error naming that column; other columns are ignored, so they may repeat.
5. Optional, read when present: `SHORTNAME`, `DisplayName`, `CONSUMER_NAME`, `EXAMPLE_UCUM_UNITS`, `ORDER_OBS`, `RELATEDNAMES2`. An empty value means absent.
6. Values are trimmed of surrounding whitespace.
7. `LOINC_NUM` is parsed with release-aware parsing (spec/01 rule 7), so a listed exception loads under its published spelling and any other check-digit mismatch is a row error.
8. Every row error names the row's starting line, plus the column where one applies. Each bad row produces one error, the first found, and reading continues with the next row. A CSV syntax error, or bytes that are not UTF-8, spoil the whole *record*: the reader skips to its end, still tracking quotes, so the rest of a quoted field that spans lines is never read as a row. I/O errors, line counter overflow and the size limit in rule 10 stop iteration.
9. A quote that is never closed makes its record run on to the next `"` or to the end of the file, taking in good rows that no reader can tell apart from the field. Every reader therefore says which line the last row ended on (`last_line`) as well as where it started (`line`), so a caller who skips errors can see how much was lost. Trailing blank lines and end of input leave the most recent record’s line numbers unchanged.
10. A raw CSV record, including line endings and any initial byte order mark, may occupy at most 1 MiB. A larger record stops reading with an error naming its first line. This bounds both physical lines and multiline fields.
