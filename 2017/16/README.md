# [2017, Day 16: Permutation Promenade](https://adventofcode.com/2017/day/16)

The input consists of (typically) 10,000 instructions how to manipulate a permutation of 16 elements `a`...`p`. These instructions can be:
- move the N last elements to the front
- swap two elements by their index
- swap two elements by their value

Initially, the list of items is ordered lexicographically.

**Part 1** asks for the order after running all instructions once.

**Part 2** asks for the order after running 1,000,000,000 repetitions of all instructions.


## Solution Notes

Part 1 is quite simple, part 2 makes a straightforward implementation unfeasible thanks to a ridiculously large amount of iterations. But like many puzzles of that general scheme, it is eventually solvable by detection a pattern or (in this case) a cycle.

* Part 1, Python: 234 bytes, ~100 ms
* Part 2, Python: 309 bytes, ~750 ms
