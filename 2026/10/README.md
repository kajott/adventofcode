# [2026, Day 10: Icy Expanse](https://adventofcode.com/2026/day/10)

The input consists of (typically) 5 independent mazes of varying sizes from 30x8 to 100x50. In these mazes, there are between 2 and 10 start position markers (`@`) and the same number of target markers (`S`).

**Part 1** asks for the shortest path from each start to its target.

**Part 2** asks for the shortest path that puts *all* `@`s into the `S`es at the same time, while only being able to perform the same motion across all `@`s at a time step.


## Solution Notes

Since all of the mazes are nicely segregated into separate sub-mazes with a start and target position in each of them, part 1 is basically just doing a few bog-standard BFSes in sequence. Easy.

This approach doesn't fly for part 2, as the problem space justs explodes. The only sane way to get through this unscathed seems to be a proper A* search with a precisely set up heuristic function.

* Part 1, Python: 314 bytes, <100 ms
* Part 2, Python: 603 bytes, ~2 s
