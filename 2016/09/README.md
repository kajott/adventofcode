# [2016, Day 9: Explosives in Cyberspace](https://adventofcode.com/2016/day/9)

The input consists of a single (typically) 8000-character string of random uppercase letters and several parenthesized "markers" in the form `(AxB)`, with `A` and `B` being decimal numbers. When a marker is encountered, it means that the following `A` characters are to be repeated `B` times.

**Part 1** asks for the length of the string after expanding the markers in a naive way, i.e. if there are two markers immediately following each other, only the first marker is evaluated and the second marker is put into the output verbatim (but possibly repeated multiple times, due to the effects of the first marker).

**Part 2** asks the same, but with recursive expansion of markers.


## Solution Notes

I accidentally implemented part 2 first, with full string expansion. Let's just say that things didn't go as well as expected ... it's really important to only compute the *length* of the data in part 2, not the data itself.

Regarding part 1: that's just a simplified version of part 2 without recursion applied.

* Part 1, Python: 155 bytes, <100 ms
* Part 2, Python: 186 bytes, <100 ms
