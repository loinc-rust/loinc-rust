# 01: LOINC term codes

1. A LOINC term code (`LOINC_NUM`) is an item number, a hyphen, and one check digit: `8480-6`.
2. The item number is 1 to 7 ASCII digits (LOINC has passed 99999; 7 leaves headroom).
3. The item number has no leading zero, so each code has exactly one spelling.
4. The check digit is the LOINC mod-10 (Luhn) digit of the item number:
   1. Number the digits from the right, starting at 1.
   2. Double each odd-position digit and add up the digits of the products.
   3. Add the even-position digits.
   4. The check digit is `(10 - total mod 10) mod 10`.

   Worked example from the Users' Guide: `12345` gives check digit `5`.
5. Parsing rejects, with a typed error: empty input, no hyphen, an empty item, a non-digit, a too-long item, a leading zero, a check segment that is not exactly one character, and a check digit that does not match.
6. Codes order by item number (`718-7` before `8480-6`), not by text. Two codes with the same item number (possible only through rule 7) order by check digit.
7. A few published codes have a check digit that does not match rule 4. Regenstrief keeps them unchanged and lists them in Users' Guide Appendix C.1 (for example `11491-6`, whose rule 4 digit is `8`). Release-aware parsing accepts exactly the spellings on that list and keeps them as published. Strict parsing (rule 5) still rejects them, and building a code from an item number always computes the rule 4 digit, so it never yields a listed code. Every other check-digit mismatch is an error in both modes.
