# [2026, Day 7: Lava Flows](https://adventofcode.com/2026/day/7)

The input consists of (typically) 800 descriptions of the 2D positions of points identified by random 1-to-6-letter strings. Point positions can either be given directly, as a delta to another point, or as an indication that point C is exactly half-way between two other points A and B.

**Parts 1 and 2** ask for the coordinates of specific named points, respectively.


## Solution Notes

Part 1 is nice and fun; the input is so benign that the entire definition set can be repeatedly applied in forward direction until the requested point is found.

For part 2, my initial hunch was that indirect relations also need to be resolved; for example, if a rule says "X is -123,+456 from Y", and X is known, but Y isn't, the delta needs to be applied in reverse. While this was true in principle, it's only one piece of the puzzle &ndash; with backward rules, I still managed to resolve only ~300 of the 800 points, the target point (of course) not included.

By graphing the relations of the rules to each other, the reason for this became clear: Some points are only referenced indirectly by _multiple_ rules &ndash; a simple forward/backward solver thus can't deduce the entire set. So, to my great disappointment, this entire puzzle turned out to be just another disguised linear system of equations, and one with more variables than equations to boot. Hence, my first approach was to use the Z3 solver library which already proved useful for similar puzzles in the past. I don't count that as a truly satisfactory solution though, so I revisited the problem several days later and finally rolled my own Gaussian Elimination code.

* Part 1, Python: 353 bytes, <100 ms
* Part 2, Python (Z3): 383 bytes, ~250 ms
* Part 2, Python (Gaussian Elimination): 564 bytes, ~300 ms
