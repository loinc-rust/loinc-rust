# 06: The in-memory store

1. Every query returns terms in code order (spec/01 rule 6), so results are deterministic.
2. Loading from a table fails on the first row error or on a duplicate code.
3. Search matches terms whose code, names, synonyms, or component contain every whitespace-separated query word, ignoring case. An empty query matches nothing.
4. Axis and class filters compare whole values, ignoring ASCII case. An empty method value matches terms that have no method.
