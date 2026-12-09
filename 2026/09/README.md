# [2026, Day 9: Peaceful Parlor](https://adventofcode.com/2026/day/9)

The input consists of a (typically) 140x140 grid, sparsely populated with the characters `|`, `-`, `L`, `J`, `F`, `7`, denoting the directions and corners of traces, `.` (empty space), and `#` (obstructions).

The goal is to fill every empty space with a trace or corner. Traces may not cross each other.

**Part 1** asks to complete the unambiguous parts of the grid, e.g. by connecting adjacent traces with empty space between them, putting in corners at the outer corners of the grid and near obstructions, etc.

**Part 2** asks to comlete the grid fully, using the additional constraint that there shall be exactly one closed loop of traces filling the entire grid.


## Solution Notes

This is a very tough and finicky puzzle; getting all the corner cases right is quite the nightmare.

In the end, it all boils down to establishing rules how to fill in missing spots and applying them repeatedly until the grid is solved. For part 1, these rules are relatively straightforward: If an empty cell has two incoming ports or two obstructions on its four edges, a suitable piece can be inserted there.

Part 2 raises the bar considerably; for many contestants (myself included), it seemed like some kind of backtracking, i.e. a proper BFS or DFS, would be required. Others looked at connected component analysis. In the end, the answer turned out to be much simpler than feared: Due to the construction of the inputs, the only thing that's required is a _proper_ check for loops, and then the entire thing can be solved in very little time without any terribly fancy tricks.

Getting to that "proper" check is the complicated part though. The gist is as follows: For every empty cell that has only one incoming port and at most one obstruction, there are two or three possible pieces that could be inserted. Some of these possible pieces can be excluded &ndash; specifically, those that would create a loop where the empty cells at both ends of the line segment are located at the same coordinates. If a cell has exactly one possible piece that fits and doesn't create such a loop, it can be entered.

The code size is quite substantial here, due to all the rules that need to be implemented. I can imagine that this could be golfed even tighter, but I didn't pursue it any further. Instead, I even created a version that's almost 100 bytes larger, but visualizes the resulting maze in glorious Unicode box drawing characters.

* Part 1, Python: 526 bytes, ~250 ms
* Part 2, Python: 868 bytes, ~250 ms
