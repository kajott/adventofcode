# [2016, Day 13: A Maze of Twisty Little Cubicles](https://adventofcode.com/2016/day/13)

The task describes an infinite 2D grid of positive (x,y) coordinates. The player starts at position (1,1) and can move one unit in any of the four cardinal directions per time step.

A cell can be entered only if `popcnt(x*x + 3*x + 2*x*y + y + y*y + c)` is even. The constant `c`, a (typically) 4-digit number, is the puzzle input.

**Part 1** asks for the shortest path to reach position (31,39).

**Part 2** asks how many distinct cells can be reached in up to 50 steps.


## Solution Notes

A simple breadth-first search puzzle with a nice maze generator function. The algorithm runs fast enough that I could even skip the "don't re-visit already visited nodes" optimization for part 1. (For part 2, it's required, but not because of runtime, but because the visited node list is the *result*.)

* Part 1, Python: 236 bytes, <100 ms
* Part 2, Python: 253 bytes, <100 ms
