# [2018, Day 6: Chronal Coordinates](https://adventofcode.com/2018/day/6)

The input consists of (typically) 50 2-to-3-digit 2D coordinates of objects on an infinite 2D grid.

Around each object, there's an area where this object is uniquely the closest object on the grid, as measured by Manhatten distance. Cells which are equally close to multiple objects don't count. The closest area can become infinite for objects which are close to the edges of the populated area of the grid.

**Part 1** asks for the largest finite closest area.

**Part 2** asks for the number of cells on the grid where the sum of the Manhattan distances to _all_ objects is less than 10000.


## Solution Notes

If there is an elegant solution that doesn't require brute-force calculation of the minimum distance for all points on the plane, I didn't find it. The bounding box of all input points was small enough (300x300-ish) to make this just barely feasible though.

I used a neat little (though probably obvious) trick to detect the infinite-area sections: I process an additional extra row or column on each edge of the bounding box, and every unique nearest-point solution in this area is marked as being not eligible for the final result.

This is also one of the puzzles where part 2 is actually easier to implement (and compute) than part 1.

* Part 1, Python: 357 bytes, ~2 s
* Part 2, Python: 255 bytes, ~750 ms
