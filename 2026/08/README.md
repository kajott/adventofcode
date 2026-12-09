# [2026, Day 8: Word Pass](https://adventofcode.com/2026/day/8)

The input consists of three parts:
- a "seed", a random (typically) 8-latter lowercase string
- a start position
- a length

The task describes a method by which an arbitrarily long string can be produced by iteratively appending new substrings:
- At the start (N=0), the string is the seed.
- At the N'th following step, characters N to 2*N (with 1-based indices) are appended in reverse order.

**Part 1** asks for the part of the expanded string that's named in the input.

**Part 2** asks the same, but increases the start position by 10^14.


## Solution Notes

Part 1 is just blindly following the description, with only the minor nuisance of 1-based indexing and Python's awkward syntax for reversed slices, in particular the fact that `x[b-1:a-1:-1]` is **not** the same as `x[a:b][::-1]` &ndash; the former has a few surprising edge cases!

The twist in part 2 was very obvious. Usually, for this kind of puzzle, there's some kind of repeating pattern in the output that needs to be recognized and taken advantage of. However, there is simply no meaningful repetition going on in this case due to the constant reversals at odd indexes; in fact, the pattern is surprisingly chaotic for how simple its construction is!

The proper way to deal with this task is really reverse the construction: At each step, N new letters are added, like a triangle. There's a well-known mathematical rule to get from a requested letter index to this number N as well as the index _within_ that N'th addition. Then, the index where this letter has been copied from can be computed as well, and the entire look-up procedure can be repeated again, until the index ends up within the seed.

Part 2 can be implemented with tail recursion or in an iterative manner. The former looks beautiful, but the letter is a bit smaller, despite being a bit messier.

* Part 1, Python: 134 bytes, <100 ms
* Part 2, Python (tail recursion): 210 bytes, <100 ms
* Part 2, Python (iteration): 193 bytes, <100 ms
