# [2018, Day 13: Mine Cart Madness](https://adventofcode.com/2018/day/13)

The input consists of a (typically) 150x150 grid of lines (vertical and horizontal, `|` and `-`) with corners (`\` and `/`) and intersections (`+`). On these lines, there are (typically) 17 objects with an initial direction (`<`/`>`/`^`/`v`).

The objects follow the tracks. At each time step, they move one cell forward, and if they arrive at a corner, they turn accordingly. If they arrive at an intersection, they may turn, according to a per-object fixed repeating pattern: turn left, go straight ahead, turn right.

Objects are moved in raster-scan order of their position at the beginning of a time step.

**Part 1** asks for the coordinate where the first collision between two objects occurs.

**Part 2** asks for the position of the last remaining object if all colliding objects are removed from the grid.


## Solution Notes

This puzzle is rather frustrating because bugs creep in far too easy and if they do, you don't have any idea what exactly went wrong -- you just get an incorrect result, and that's it. For example, I was stuck for a while because my crashed cart removal code was buggy: it sometimes removed the wrong carts, but that only happened on the real input, not in the examples :(

* Part 1, Python: 480 bytes, <100 ms
* Part 2, Python: 569 bytes, ~150 ms
