# [2017, Day 3: Spiral Memory](https://adventofcode.com/2017/day/3)

The task describes an infinite 2D grid on which integers are instribed in a spiraling fashion, starting at 1 in the center, 2 to the right, 3 on top, and then continuing in a counter-clockwise spiral.

The input is a (typically) 6-digit number, marking a certain spot on the grid.

**Part 1** asks for the Manhattan distance between the marked number and the number 1 (center).

The grid setup is changed for part 2. The grid is initialized with all zeros, except for a 1 in the center. Then, using the same spiraling order as initially described, cells are populated with nonzero numbers by adding up the numbers in their 3x3 neighborhood.

**Part 2** asks for the first number that is written into the new grid that is larger than the input number.


## Solution Notes

The hardest part of these puzzles is wrapping your head around the spiral data organization. I solved part 1 in an (I think) rather clever way that doesn't compute the target cell's coordinates explicitly; while this results in a very compact implementation, it's not reusable for part 2, where an explicit spiral walk is really required. The field size is surprisingly small though: For my input, an 8x8 field would already be sufficient, though my implementation uses a field that's roughly twice as big, in case anybody uses it for larger input numbers.

* Part 1, Python: 68 bytes, <100 ms
* Part 2, Python: 202 bytes, <100 ms
