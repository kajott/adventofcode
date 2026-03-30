# [2018, Day 17: Reservoir Research](https://adventofcode.com/2018/day/17)

The input describes (typically) 1500 vertical or horizontal lines in a 2D grid, with 3-to-4-digit values for the fixed X/Y position and the start and end of the line on the opposite axis. These lines form obstacles in the 2D space.

The task revolves about simulating water that drops down from a fixed position into the grid. Water flows downward, but when it hits an obstacle, it will fill it row by row. A simulation of water pressure and Pascal's law is not required, i.e. if there's a basin with a barrier in the middle, only the half where water drips in is completely filled.

**Part 1** asks how many cells of the grid contained water at least once if the simulation is run until the first water drops out below the grid.

**Part 2** asks how many cells of the grid contain "resting" (not dripping) water at the end of the simulation as in part 1.


## Solution Notes

The rules are moderately easy to understand, but the details are hard to get right in practice. My initial approach was to perform a "drop-by-drop" simulation of the water flow, which is a dead end. A slightly smarter algorithm that follows the water downward to the closest ground and spills whole rows there is much more efficient.

As the difference between the solutions for parts 1 and 2 would really just be a single byte, I didn't bother to generate separate implementations. Instead, the one program here generates the answers for both parts. As a bonus, there's a simple visualization script that renders the final water map into a `ppm` file.

* Parts 1+2, Python: 725 bytes, ~2 s
