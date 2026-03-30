# [2015, Day 5: Doesn't He Have Intern-Elves For This?](https://adventofcode.com/2015/day/5)

The input consists of (typically) 1000 random 16-letter lowercase strings.

A string is considered valid if it 

**Part 1** asks how many of the strings fulfill all of the following three conditions:
- there are at least three instances of the letters `a`, `e`, `i`, `o`, `u`
- at least one letter is doubled (`aa`...`zz`)
- none of the substrings `ab`, `cd`, `pq`, `xy` occur

**Part 2** asks how many of the strings fulfill all of the following two conditions:
- there's at least one pair of letters that appears twice in the string, without overlaps (e.g. `xyxy`)
- there's at least one `ABA` pattern in the string (with `A`, `B` being any lowercase letter)


## Solution Notes

It seems that this puzzle is specifically tailored to be easily solvable with regular expressions.

* Part 1, Python: 142 bytes, <100 ms
* Part 2, Python: 117 bytes, <100 ms
