# [2026, Day 4: Perilous Pier](https://adventofcode.com/2026/day/4)

The input consists of (typically) 4000 strings of 1 to 8 random lowercase letters and question marks.

The goal is to find the minimum length of a pattern that, when repeated infinitely, matches all letters in a string, with the question marks acting as wildcards.

**Part 1** asks for the sum of the minimum pattern lengths of all strings.

**Part 2** asks for the pattern length of a single string, formed by concatenating all strings of the input.


## Solution Notes

It's relatively simple once you get the hang of it: Brute-force assume ever-increasing lengths and check if the letter constraints fit a pattern of that length without collisions.

The part 2 solution is very slow and can be sped up more than tenfold by putting a strategic `if f:break` into the penultimate line. However, that would cost another 12 bytes at least, and the runtime is still somewhat acceptable as-is, so I went without it.

* Part 1, Python: 149 bytes, <100 ms
* Part 2, Python: 150 bytes, ~5 s
