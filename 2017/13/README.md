# [2017, Day 13: Packet Scanners](https://adventofcode.com/2017/day/13)

The input consists of (typically) 40 pairs of 2-digit positions and 1-to-2-digit "depth" values. At each of the mentioned positions, a "scanner" is deployed that is roving back and forth a corridor whose size is specified in the depth parameter. Each move of a scanner takes one time unit. All scanners start at position 0 inside their corridor.

The goal of the task is to traverse the grid from the first to the last position. Moving from one position to the next takes one time unit; standing still or moving backwards is not possible. If the player enters a position with a corridor *and* that corridor's scanner is at position 0, it is "caught". Positions without scanner corridors are always safe.

**Part 1** asks where the player would be caught during a naive run.

**Part 2** asks at which time step the player would need to start its run so it's not caught.


## Solution Notes

The obvious way to solve this is to perform a full simulation of all scanner positions. This isn't necessary though, as they move regularly and a stateless solution can be found that computes the scanner position at any point in time. This makes the code much more compact.

For part 2, I just did a brute-force simulation of all delay values. Even though the answer is well into the millions, this is fast enough to be reasonable.

* Part 1, Python: 149 bytes, <100 ms
* Part 2, Python: 167 bytes, ~5 s
