# [2016, Day 3: Squares With Three Sides](https://adventofcode.com/2016/day/3)

The input consists of (typically) 1700 3-tuples of 2-to-3-digit numbers.

**Part 1** asks how many of these tuples can possibly be the side lengths of a triangle.

**Part 2** asks the same, but with the tuples in transposed order, i.e. every group of 3 consecutive lines in the input forms 3 tuples, but not horizontally, but vertically.


## Solution Notes

Part 1 is a nice oneliner that almost fits onto a normal 80-column terminal screen, and part 2 is only marginally more complex, as it's just an additional transposition.

* Part 1, Python: 84 bytes, <100 ms
* Part 2, Python: 143 bytes, <100 ms
