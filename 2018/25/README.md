# [2018, Day 25: Four-Dimensional Adventure](https://adventofcode.com/2018/day/25)

The input consits of (typically) 1400 signed single-digit 4D coordinates.

From these points, clusters are formed; any pair of points with a Manhattan distance of at most 3 units form a cluster.

The task asks how many clusters there are in the input.


## Solution Notes

4D coordinates may sound scary at first, but the task is actually independent of the input's dimensionality, so it's nothing to worry about. The only surprise here is that one can not simply add points to constellations one at a time, as later points may join two hitherto distinct constellations together. Still, the problem size is small enough to brute-force through it.

* Part 1, Python: 271 bytes, ~7 s
