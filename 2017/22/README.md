# [2017, Day 22: Sporifica Virus](https://adventofcode.com/2017/day/22)

The input consists of a (typically) 25x25 grid of cells with random binary states. A directional cursor is introduced in the task description, starting at the grid center, facing right.

At each time step, the cursor toggles the state of the cell it is on. Based on the original state, it then turns left (0) or right (1) and makes one step forward.

**Part 1** asks how many time steps cause a 0-to-1 transition in a cell when simulating 10,000 time steps.

For part 2, the binary grid is extended to four states. The input's two states map to states 0 and 2, and instead of toggling, the cursor increments a cell's state modulo 4. The 4 states also map to 4 different turning instructions of the cursor: left (0), no turning (1), right (2), reverse (3).

**Part 2** asks how many time steps cause a 1-to-2 transition in a cell when simulating 10,000,000 time steps of the revised rule.


## Solution Notes

Part 1 is a simulation of the well-known [Langton's Ant](https://en.wikipedia.org/wiki/Langton's_ant), and part 2 is a specific [Turmite](https://en.wikipedia.org/wiki/Turmite) variant that interestingly shows purely chaotic behavior. Overall a fun puzzle where complex numbers come in handy for code golf. Note how part 2's rules, while seemingly much more complex, don't translate into significantly more code.

* Part 1, Python: 220 bytes, <100 ms
* Part 2, Python: 229 bytes, ~5 s
