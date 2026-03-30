# [2016, Day 17: Two Steps Forward](https://adventofcode.com/2016/day/17)

The task describes a small (4x4) maze, with the player starting in one corner and needing to find a path to the opposite corner. Whether there's a path to one of the four neighbor cells is determined dynamically, using the following procedure:
- start with a random lowercase 8-letter string (the puzzle input)
- concatenate to that the path taken so far, consisting of the letters `U`, `D`, `L`, `R` for up, down, left, right, respectively
- compute the MD5 hash of the resulting string
- examine the first four hexadecimal digits of the hash
- if the first digit is hexadecimal `b` or higher, the path to the cell above the current one is open (unless the current position is already at the top of the maze)
- similarily, the following three hexadecimal digits encode the state of the paths down, left and right, in that order

**Part 1** asks for the shortest path through the maze.

**Part 2** asks for the length of the _longest_ possible path through the maze.


## Solution Notes

Now that's what I call a neat maze generator! Apart from that, it's standard BFS fare; even part 2, which initially sounds scary, is fairly easy when following the rules properly.

* Part 1, Python: 273 bytes, ~100 ms
* Part 2, Python: 286 bytes, ~3.5 s
