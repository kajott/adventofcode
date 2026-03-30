# [2018, Day 3: No Matter How You Slice It](https://adventofcode.com/2018/day/3)

The input consists of (typically) 1300 3-digit 2D coordinates and 2-digit 2D extents, describing rectangles on a grid.

**Part 1** asks how many cells of the grid are occupied by more than one of the rectangles.

**Part 2** asks to identify the rectangle that has no overlaps with any other rectangle.


## Solution Notes

The apparent 1Kx1K problem size turned out to be a much smaller problem than it seemed, as the patches are very small and the resulting list of occupied fields is quite sparse.

* Part 1, Python: 197 bytes, ~350 ms
* Part 2, Python: 291 bytes, ~1 s
