# [2016, Day 1: No Time for a Taxicab](https://adventofcode.com/2016/day/1)

The input consists of (typically) 170 movement instructions, each consisting of a rotation (`L` or `R`) and a 1-to-3-digit number of steps. These instructions are to be carried out on an infinite 2D grid, starting at the origin, facing north.

**Part 1** asks for the Manhattan distance between the origin and the end point of the path.

**Part 2** asks for the Manhattan distance between the origin and the first point along the path that's visited twice.


## Solution Notes

A nice 2D grid puzzle. As usual in this category, turning can be elegantly implemented by (ab-?)using complex numbers.

* Part 1, Python: 142 bytes, <100 ms
* Part 2, Python: 212 bytes, <100 ms
