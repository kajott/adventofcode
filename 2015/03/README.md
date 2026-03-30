# [2015, Day 3: Perfectly Spherical Houses in a Vacuum](https://adventofcode.com/2015/day/3)

The input consists of (typically) 8000 2D walking directions (`<`, `>`, `^`, `v`) on an infinite 2D grid.

**Part 1** asks how many cells in the grid are visited at least once.

**Part 2** asks the same, but now there are _two_ "cursors", starting at the same position, and executing instructions alternatingly.


## Solution Notes

Two easy puzzles, the main ingredients of which are sets (for tracking visited cells) and complex numbers (for convenient 2D coordinate manipulation).

* Part 1, Python: 109 bytes, <100 ms
* Part 2, Python: 128 bytes, <100 ms
