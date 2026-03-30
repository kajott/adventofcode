# [2016, Day 14: One-Time Pad](https://adventofcode.com/2016/day/14)

The input consists of a random (typically) 8-letter lowercase "seed" for random number generator. To this seed, an increasing number in decimal ASCII is to be added.

A number is considered valid if the hexadecimal MD5 digest of the combined string (seed and number) contains a "triplet" of three identical hexadecimal digits in a row, *and* any of the next 1000 numbers results in an MD5 digest containing a quintuplet of the same hexadecimal digit.

**Part 1** asks for the 64th valid index.

**Part 2** asks the same, but instead of hashing the seed-and-number string once, the resulting MD5 hash (in lowercase hexadecimal) is hashed again and again, for a total of 2016 extra iterations.


## Solution Notes

The only way I can think of solving this puzzle is the straightforward one, possibly with caching (which is pretty much obligatory in part 2 and "nice to have" in part 1). Even so, part 2 takes a quite long.

* Part 1, Python: 198 bytes, ~2 s
* Part 2, Python: 271 bytes, ~30 s
