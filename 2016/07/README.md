# [2016, Day 7: Internet Protocol Version 7](https://adventofcode.com/2016/day/7)

The input consists of (typically) 2000 random 50-to-140-letter lowercase strings. Inside these strings, they may be any number of non-overlapping marked substrings enclosed in square brackets (`[]`).

**Part 1** asks how many of the strings contain an "ABBA" pattern (with A and B being placeholders for any combination of distinct letters) in the non-marked parts.

**Part 2** asks how many of the strings contain an "ABA" pattern in the non-marked parts **and** a corresponding "BAB" pattern (with the same letters) in the marked parts.


## Solution Notes

The heavy lifting for part 1 can be done with a regular expression containing backreferences; that doesn't work for part 2 though, as the matches can (and do) overlap. However, regular expressions aren't *fully* out of the equation either, because they're the most convenient way (that I can think of at the moment) to split the string into bracketed and non-bracketed sections.

* Part 1, Python: 147 bytes, <100 ms
* Part 2, Python: 208 bytes, <100 ms
