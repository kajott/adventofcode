# [2016, Day 5: How About a Nice Game of Chess?](https://adventofcode.com/2016/day/5)

The input consists of a single random (typically) 8-character lowercase string. To that string, an counter (as ASCII decimal) starting from 0 is to be appended and the MD5 hash is to be computed on the combined string. Such a hash is only considered valid if its hexadecimal representations starts with five zeroes.

**Part 1** asks for the sixth hexadecimal digits of the first 8 valid hashes.

**Part 2** asks for an 8-letter hexadecimal result too, but with different rules: In every valid hash, the sixth hexadecimal digit specifies the _position_ in the result where to put the seventh hexadecimal digit. Positions start at zero; invalid positions (8 or above) are ignored.


## Solution Notes

Not much of a puzzle, just a plain programming task that takes an annoyingly long time to compute without any way to optimize it significantly.

* Part 1, Python: 123 bytes, ~10 s
* Part 2, Python: 172 bytes, ~40 s
