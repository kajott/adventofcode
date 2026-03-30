# [2016, Day 18: Like a Rogue](https://adventofcode.com/2016/day/18)

The input consists of a (typically) 100-bit binary sequence.

At each time step, each bit of the sequence is reconstructed based on the state of itself (B) and its two neighbors (A, C) before the update operation. It is set to `1` if and only if `ABC` are `110`, `011`, `100` or `001`. Neighbor tiles outside the sequence are assumed to be `0`.

**Parts 1 and 2** ask for the cumulative number of `1` bits after 39 and 399999 iterations, respectively.


## Solution Notes

A simple 1D cellular automaton (rule 90 or 165, depending on definition) with trivial boundary conditions that can be easily implemented in Python by adding a single "safe" block at the end of the row. (The boundary on the left side establishes itself as a result of Python's negative index semantics.) The iteration count in part 2 is low enough to make it solvable without cycle detection (though the result looks suspiciously like there *is* a cycle somewhere that could be exploited).

* Part 1, Python: 146 bytes, <100 ms
* Part 2, Python: 150 bytes, ~7 s
