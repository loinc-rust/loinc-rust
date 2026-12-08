# 04: Terms

1. A term holds a code, six parts, a class, a class type, a status, a long common name, and optional short, display, and consumer names, example UCUM units, order/observation type, and synonyms.
2. Code, the five required parts, class, class type, status, and long common name are required.
3. Status (`STATUS`): `ACTIVE`, `TRIAL`, `DISCOURAGED`, `DEPRECATED`.
4. Class type (`CLASSTYPE`): `1` laboratory, `2` clinical, `3` claims attachments, `4` surveys.
5. A coded value outside its set is an error naming the value, never silently mapped.
6. `RELATEDNAMES2` splits on `;`. Each synonym is trimmed, and empty ones are dropped.
7. A term's preferred human-readable name is its display name, falling back to its long common name.
