# [2017, Day 19: A Series of Tubes](https://adventofcode.com/2017/day/19)

The input consists of a (typically) 200x200 2D grid containing a single path, represented as ASCII art with the characters `-`, `|`, and `+` at any corner. The path self-intersects, but there are no junctions; when traversing an intersection, the direction is not changed.

There are letters at several random positions on the path.

**Part 1** asks for the order of the letters that are encountered while traversing the path.

**Part 2** asks for the number of steps that are taken until the final letter is encountered.


## Solution Notes

A fun little simulation puzzle that can be solved with multiple representations of the track, position and direction data. I chose a dictionary and complex numbers for brevity.

Since it's trivial to generate results for both parts with almost the same code, but generating a result for only one part saves a few bytes, I've done a combined _and_ separate implementations here.

* Part 1, Python: 262 bytes, <100 ms
* Part 2, Python: 242 bytes, <100 ms
* Parts 1+2, Python: 279 bytes, <100 ms
