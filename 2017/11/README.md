# [2017, Day 11: Hex Ed](https://adventofcode.com/2017/day/11)

The input consists of (typically) 8000 movement instructions in a hexagonal grid (`ne`/`n`/`nw`/`sw`/`s`/`se`).

**Part 1** asks how far away from the starting location the end location is.

**Part 2** asks how far away from the starting location the furthest-away point of the path is.


## Solution Notes

Not an outstanding puzzle at all; the hardest part is getting the hex coordinate logic right. Like in many puzzles like this, I (mis-)used complex numbers as lightweight wrappers for 2D coordinates.

* Part 1, Python: 167 bytes, <100 ms
* Part 2, Python: 194 bytes, <100 ms
