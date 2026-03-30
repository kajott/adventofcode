# [2015, Day 8: Matchsticks](https://adventofcode.com/2015/day/8)

The input consists of (typically) 300 random 1-to-30-letter strings. The strings are enclosed in double quotes and follow C-style escaping rules: `\"` and `\\` encode a `"` and `\`, respectively, and `\x` followed by two hexadecimal digits encodes a single arbitrary ASCII character.

**Part 1** asks for the sum of lengths of the encoded strings (including the enclosing quotes) minus the lengths of their decoded counterparts.

**Part 2** asks for the sum of lengths of the strings when they are encoded _again_ minus the lengths of the originally encoded strings.


## Solution Notes

The good news is that both parts are solvable with one-liners. The bad news, however, is that part 1 requires evil `eval` to do this in the most compact way. Oh well ...

* Part 1, Python: 65 bytes, <100 ms
* Part 2, Python: 66 bytes, <100 ms
