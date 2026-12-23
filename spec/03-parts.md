# 03: The six axes

1. Every term has a component, property, time, system, and scale. A method is optional and is present only when it changes how the result is read.
2. Component, property, time, system, and method are open text, kept exactly as published (after trimming).
3. Scale (`SCALE_TYP`) is a closed set: `Qn`, `Ord`, `OrdQn`, `SemiQn`, `Nom`, `Nar`, `Multi`, `Doc`, `Set`, `-`, `*`. Matching is case-sensitive. A later LOINC release may add a scale, so `Scale` is `#[non_exhaustive]` and `Scale::ALL` is a slice: adding one does not break callers.
4. The fully specified name joins the parts with `:` in axis order, adding the method last only when present.
5. Parsing a fully specified name needs 5 or 6 parts, each trimmed of surrounding whitespace. A trailing empty method means no method. A required part may not be empty. A part containing `:` makes the name ambiguous, so readers use the table's six columns instead.
