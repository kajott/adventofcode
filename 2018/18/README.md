# [2018, Day 18: Settlers of The North Pole](https://adventofcode.com/2018/day/18)

The input consists of a (typically) 50x50 grid with each cell in one of three states: "open", "acre" or "lumberyard".

With each time step, the grid evolves as follows:
- "Open" turns into "tree" if there are at least 3 neighboring cells with trees.
- "Tree" turns into "lumberyard" if there are at least 3 neighboring cells with lumberyards.
- "Lumberyard" turns into "open" if there's not at least 1 tree *and* 1 lumberyard in the neighborhood.

Neighbor cells are counted in all eight directions. The area outside the grid is (and stays) permanently "open".

**Parts 1 and 2** ask for the number of trees and lumberyards after 10 and 1,000,000,000 time steps, respectively.


## Solution Notes

This puzzle is very similar to 2018 day 12: A straightforward cellular automaton simulation (this time in 2D) with an absurdly large iteration count. Again, the task in part 2 is to recognize a pattern in the output over time; specifically, that there is a cycle in which the whole world's state starts to oscillate after a few hundred iterations.

* Part 1, Python: 457 bytes, <100 ms
* Part 2, Python: 562 bytes, ~3 s
