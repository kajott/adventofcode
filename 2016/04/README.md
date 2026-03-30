# [2016, Day 4: Security Through Obscurity](https://adventofcode.com/2016/day/4)

The input consists of (typically) 950 strings, each of which consists of 2-7 groups of random 3-to-13-letter lowercase strings (the "name"), a 3-digit number (an "ID"), and another random 5-letter lowercase string (a "checksum").

**Part 1** asks for how many of the strings, the "checksum" reflects the (ordered) top-5 frequencies of the letters in the "name".

**Part 2** asks for the ID of some specifically-named string. However, the names need to be "decoded" first by "incrementing", modulo 26, all letters by the value of the ID.


## Solution Notes

Nothing remarkable here puzzle-wise, all the fun is in the golfing.

* Part 1, Python: 178 bytes, <100 ms
* Part 2, Python: 151 bytes, <100 ms
