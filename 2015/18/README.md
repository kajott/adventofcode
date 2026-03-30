# [2015, Day 18: Like a GIF For Your Yard](https://adventofcode.com/2015/day/18)

The input consists of a (typically) 100x100 grid, densely populated with objects.

At each time step, an object is removed if not exactly 2 or 3 of its 8 immediate neighbor cells contain an object. Likewise, an object spawns in an empty cell if there are exactly 3 objects in the neighborhood.

**Part 1** asks for the number of objects in the grid after 100 time steps.

**Part 2** asks the same, but with forcing objects to be present in the four corners of the grid, regardless of the other rules.


## Solution Notes

A 2D cellular automaton simulation without any unusual bells and whistles.

* Part 1, Python: 292 bytes, ~1 s
* Part 2, Python: 350 bytes, ~1 s
