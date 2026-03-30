# [2017, Day 14: Disk Defragmentation](https://adventofcode.com/2017/day/14)

The input consists of a single (typically) 8-character random string of lowercase letters. This is used to construct a pseudo-random 128x128 binary grid; each row corresponds to the bits of the hash of a string consisting of the input and the row number, starting at zero, e.g. `abcdefgh-123`. The hashing algorithm used is "knot hash", as introduced on [day 14](../14).

**Part 1** asks for the number of `1` bits in the entire grid.

**Part 2** asks for the number of separate clusters of connected `1` bits. Bits that are horizontally or vertically (but not diagonally) adjacent belong to the same cluster.


## Solution Notes

This puzzle can easily be solved by re-using most of the code of 2017 day 10 part 2. The only new aspect is the connected-component search in part 2.

* Part 1, Python: 341 bytes, ~500 ms
* Part 2, Python: 586 bytes, ~500 ms
