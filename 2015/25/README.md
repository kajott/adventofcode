# [2015, Day 25: Let It Snow](https://adventofcode.com/2015/day/25)

The input consists of (typically) 4-digit 2D coordinates of a cell in an infinite 2D grid of numbers. Coordinates start at 1.

Into this grid, numbers are written in a diagonal order: The first entry is at (1,1), the next two are at the diagonal starting below that, the next three are on the diagonal starting below the second number, the next four are on the diagonal starting below the fourth number, etc.

The first number entered is 20151125. All following numbers are computed from their immediate predecessor using the formula `(n * 252533) % 33554393`.

The task asks for the number that's written into the specified cell.


## Solution Notes

The (slightly) hard part of this puzzle is determining the ordinal number for the specified coordinates. This turns out to be quite simple; it even has a closed-form solution, exploiting the fact that the first numbers for each successive diagonal are the sum of the first _n_ natural numbers plus 1, i.e. `(n²+n)/2+1`. All that remains is running the [LCG](https://en.wikipedia.org/wiki/Linear_congruential_generator) the appropriate number of times (which is quite staggering: almost 20 million).

* Part 1, Python: 145 bytes, ~3 s
