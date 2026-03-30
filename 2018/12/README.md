# [2018, Day 12: Subterranean Sustainability](https://adventofcode.com/2018/day/12)

The input consists of a (typically) 100-element 1D binary grid, and a set of rules mapping each of the 32 possible combinations of 5 binary elements to a binary output. The grid is supposed to be infinite, and initially filled with zeroes outside of the region specified by the input. The rules specify how the grid evolves with each time step, by looking up the 5-element neighborhood centered at each cell and resolving it into the specified state.

**Parts 1 and 2** ask for the places where nonzero elements are found in the grid after 20 and 50,000,000,000 time steps, respectively.


## Solution Notes

Part 1 is a straightforward cellular automaton simulation. A little care has to be taken about the boundary conditions, but nothing out of the ordinary.

Part 2 is a different beast altogether: The requested number of iterations is so absurdly high that it's unfeasible to simulate it, regardless of which algorithm you use. So there has to be a twist, and it becomes obvious when visualizing the patterns for each generations: It turns out that the rules of the cellular automaton are chosen such that after a few hundred generations, all that remains is a streak of a few populated spots that's constantly moving to the left or right. The solution is then to just extrapolate from that.

* Part 1, Python: 289 bytes, <100 ms
* Part 2, Python: 342 bytes, <100 ms
