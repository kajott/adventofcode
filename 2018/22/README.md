# [2018, Day 22: Mode Maze](https://adventofcode.com/2018/day/22)

The input consists of a 4-digit "depth" value and a 2-to-4-digit 2D target coordinate.

The task describes an infinite 2D maze, with start at the origin and an exit at the specified position. Each cell of the maze has one of three different "terrain types" (0 to 2), which are deterministically computed from the position and the "depth" by a recursive formula.

**Part 1** asks for the sum of terrain types in the rectangle defined by the start and exit coordinates.

**Part 2** asks for the shortest path through the maze, but with a twist: During traversal, the player has one of three "tools" equipped at each time. Each terrain type is impassable for one of the tool types. Moving in any of the four cardinal directions takes 1 time unit, changing tools takes 7 time units.


## Solution Notes

Part 1 is refreshingly simple; the only special thing about it is that one needs to be familiar with modulo arithmetic, and read the fine print about how the inner cells are computed.

Part 2 is quite different: On the surface, it's a normal pathfinding puzzle, but after lots of tinkering around, it turns out that it's actually **3D** pathfinding: X, Y and current tool. With that knowledge, the implementation becomes rather straightforward again.

I have two versions: A straightforward BFS implementation, and another version that strictly decomposes the tool changing and moving steps. The latter version turned out smaller and three times faster.

* Part 1, Python: 279 bytes, <100 ms
* Part 2, Python (simple): 614 bytes, ~10 s
* Part 2, Python (optimized): 601 bytes, ~4 s
