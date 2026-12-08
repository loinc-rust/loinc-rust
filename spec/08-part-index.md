# 08: The Part index

A Part index answers "which terms use this Part?" by Part code, which a text
match on an axis (spec/06 rule 5) cannot do when two Parts share a name.

1. A Part index is built from one release's Part file and primary link file (spec/07). It is optional: the term store (spec/06) works without it.
2. Building fails on the first row error in either file, saying which file it came from; on a Part code that appears twice in the Part file; and on a link whose Part is not in the Part file. Each of these names the line.
3. A link repeated with the same term and Part counts once.
4. A link's term need not be in any term store. A query against a store skips terms the store does not hold.
5. The terms for a Part are unique and in code order (spec/01 rule 6). The Parts for a term are unique and in Part code order.
6. Parts are told apart by code, never by name: two Parts with the same name are different Parts.
