# 06: The in-memory store

1. Every query returns terms in code order (spec/01 rule 6), so results are deterministic.
2. Loading from a table fails on the first row error or on a duplicate code.
3. Search matches terms whose code, names, synonyms, or component contain every whitespace-separated query word, ignoring case. Greek sigma matches in all its forms (`Σ`, `σ`, and the final `ς`). An empty query matches nothing.
4. Lookup by code text accepts what the table reader accepts (spec/01 rule 7) and matches the exact spelling: `11491-8` never finds the row loaded as `11491-6`. The search benchmark rejects an empty table, requires all sampled codes to resolve, and divides elapsed time by completed lookups.
5. Axis and class filters compare whole values, ignoring ASCII case. An empty method value matches terms that have no method.
6. A search index built from a store returns exactly what search (rule 3) returns, in the same order, for every query. It is read-only: the store cannot change while the index exists.
7. A store can be loaded with only the terms a condition accepts. Every row is still read and checked: a row error or a duplicate code (rule 2) fails the load even where the row would not have been kept. A limited filter or search keeps only the lowest N matching codes, even for unsorted input. Zero means unlimited. All rows still undergo validation and duplicate detection.
