# [2017, Day 21: Fractal Art](https://adventofcode.com/2017/day/21)

The input consists of rules that map 2x2 binary grids to 3x3 binary grids, and 3x3 binary grids to 4x4 binary grids. These rules are to be applied repeatedly to "enhance" a (constant) 3x3 binary grid. If the grid's size is even, it's split into 2x2-cell subgrids, each of which is mapped to its 3x3 counterpart; if the grid's size is odd, it's split into 3x3-cell subgrids, which are then mapped to 4x4.

The input rules are incomplete; each input pattern is supposed to match itself and all possible rotations and flips. The output pattern, however, is *not* rotated and flipped along with it.

**Parts 1 and 2** ask how many positions are set to '1' after 5 and 18 iterations of the enhancement process, respectively.


## Solution Notes

Since the rules regarding rotations sounded pretty complex, I wrote a non-golf implementation with some visualization and debugging features first. The later golf implementation turned out surprisingly compact, though.

Regarding part 2, I was a little concerned that this might be another exercise in detecting and extrapolating patterns instead of just running the simulation a little longer, but fortunately, the problem size is still well within simulateable bounds.

* Parts 1+2, Python: 452 bytes, ~3 s
