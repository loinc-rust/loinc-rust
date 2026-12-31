# 09: Answer lists

LOINC releases describe answer lists (`LL` codes) and their answers (`LA`
codes) in `AccessoryFiles/AnswerFile/AnswerList.csv`, and bind terms to
lists in `AccessoryFiles/AnswerFile/LoincAnswerListLink.csv`.

1. Both files follow spec/07 rules 1-2: CSV as spec/05 describes, columns found by header name, and each bad row its own error naming its line and column.
2. `AnswerList.csv` has one row per answer of an enumerated list, or one row for an externally defined list. It requires `AnswerListId`, `AnswerListName`, and `ExtDefinedYN`, and reads `AnswerListOID`, `ExtDefinedAnswerListCodeSystem`, `ExtDefinedAnswerListLink`, `AnswerStringId`, `LocalAnswerCode`, `SequenceNumber`, `DisplayText`, and `Score` when present. An empty optional value means absent.
3. `AnswerListId` must be an `LL` code and `AnswerStringId`, when present, an `LA` code; another prefix is a row error that names the prefix found.
4. `ExtDefinedYN` is exactly `Y` or `N`, and `SequenceNumber`, when present, is a whole number; anything else is a row error.
5. `LoincAnswerListLink.csv` requires `LoincNumber`, `AnswerListId`, and `AnswerListLinkType`, and reads `ApplicableContext`, `LongCommonName`, and `AnswerListName` when present. `LoincNumber` is read with release-aware parsing (spec/01 rule 7) and `AnswerListId` must be an `LL` code.
6. An answer index groups list rows by list, ordered by list code (spec/02 rule 5). A list marked `Y` is externally defined: it keeps its code system and link and exposes no enumerated answers, even when a release row carries an illustrative answer placeholder. A list marked `N` is enumerated: every row is one answer with an `LA` code, and the answers are in sequence-number order, rows without a number after those with one, ties in file order.
7. Building an answer index fails on the first row error (saying which file); on rows of one list that disagree on its name or on `ExtDefinedYN`, or that give different OIDs, or for an externally defined list different code systems or links (an empty value disagrees with nothing); on an enumerated-list row without an answer code; and on a link to a list that is not in the list file. Each names the line.
8. A term may have several bindings, each keeping its list, link type, and context as published, in file order. A binding repeated exactly counts once.
9. A term's answer list for a context is the binding whose context matches exactly; failing that, the binding with no context; failing that, none. Where several match, the first in file order wins. A term with no binding has no answer list, which is not an error.
10. A link's term need not be in any term store (as spec/08 rule 4).
