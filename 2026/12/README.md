# [2026, Day 12: Unfathomable Workshop](https://adventofcode.com/2026/day/12)

The input consists of (typically) 36 different (typically) 19x19 mazes, identified by a single alphanumeric character. All mazes have entrances at the centers of all four edges. In addition, each of the mazes is associated with an equal-sized grid of recursive maze identifiers.

The task describes an expansion operation, in which the recursive grid is used to spawn a much larger grid by replacing each of its cells by the entire recursive grid referenced by it. This expansion can be applied multiple times. At the end, one final recursive replacement takes place, but this time, each cell is replaced by the normal (non-recursive) maze.

The task asks for the shortest path between the left and right edge of a specific maze with 8 levels of recursion.


## Solution Notes

Quite a complicated puzzle in terms of sheer implementation complexity.

Since the bottom-level non-recursive mazes need to be solved many times and have only four "ports" where they can be entered and left, it makes a lot of sense to precompute port-to-port distance matrices for them using simple BFSes. Easy.

For the expanded maps, there's the additional complexity that the task description explicitly allows entering from any of ports on the left edge and leave on any of the ports on the right edge. Curiously enough, the path in the example happens to be between the middle ports. This turns out to be intentional: All inputs are contructed in a benign way that effectively blocks off anything that enters on any of the ports, _except_ the four at the center of an edge. And since that's true for the first level of recursion (and the non-recursive mazes anyway), it's automatically true for all higher levels too.

With that in mind, a solution becomes palpable: For recursive mazes, port-to-port distance matrices can be built in the same way it was done for the non-recursive mazes, except that it's now a rather more complex Dijkstra search with weights pulled from the distance matrices of the non-recursive mazes instead of a plain BFS. This procedure can then be repeated 8 additional times, each one establishing distance matrices for the next higher iteration of expansion, using the distance matrices from the layer below. Finally, the result can be read as the left-to-right distance for the desired maze at level 8.

My initial implementation was non-golf due to the complexity and the lots of fine tuning to get the conditions exactly right. That one already skipped a few obvious optimizations as a sacrifice to simplicitly, and the golf version (that's otherwise a direct edit from the non-golf one) skips a few additional shortcuts to save space, ending up at around one third the performance.

* Part 1, Python: 838 bytes, ~1.5 s
