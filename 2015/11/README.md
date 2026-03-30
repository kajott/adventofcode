# [2015, Day 11: Corporate Policy](https://adventofcode.com/2015/day/11)

The task is about 8-letter lowercase strings on which an "increment" operation is defined that works like incrementing a base-26 number (i.e. the rightmost letter is incremented; if it was `z`, it's set to `a` and the next letter is incremented, and so on).

Such a string is considered valid if the following three conditions are fulfilled:
- there is a sequence of three increasing letters, e.g. `xyz` and `abc`, but not `abd`
- the letters `i`, `o` and `l` must not be present
- there must be at least two different non-overlapping pairs of equal letters, e.g. `xx` and `yy`

**Part 1** asks to repeatedly "increase" a string (the input) until it is valid.

**Part 2** asks the same, but starting at part 1's result.


## Solution Notes

Implementing the rules is a little tedious, but workable; regular expressions help a lot for rules 2 and 3. Runtime performance is a bit lacking; maybe it can be proven that the valid passwords are always in the form `...xxyzz`, `...aabcc` etc., then it would be trivial to only enumerate passwords that follow this pattern.

* Part 1, Python: 276 bytes, ~150 ms
* Part 2, Python: 314 bytes, ~6 s
