# [2015, Day 6: Probably a Fire Hazard](https://adventofcode.com/2015/day/6)

The task operates on a 1000x1000 grid of binary values, initialized to zero.

The input consists of (typically) 300 instructions to set ("turn on"), reset ("turn off"), or toggle subrectangles inside the grid, identified by two pairs of 2D coordinates.

**Part 1** asks how many cells in the grid are set after executing the input's instructions.

For part 2, the grid is redefined to contain arbitrary integer values. Turning on means incrementing by 1, turning off means decrementing (until zero), and toggling means incrementing by **2**.

**Part 2** asks for the sum of all cells after executing the input's instructions.


## Solution Notes

The puzzle is technically quite simple, but processing the 24 million single switches takes quite some time in Python. It's certainly possible to optimize that, but not under my self-imposed code golf regimen.

* Part 1, Python: 226 bytes, ~3.5 s
* Part 2, Python: 229 bytes, ~5 s
