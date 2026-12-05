# [2026, Day 5: Rhythmic Factory](https://adventofcode.com/2026/day/5)

The input consists of (typically) 9 operations that modify an integer number in one of the following ways:
- append a digit to the decimal representation
- multiply by some number
- divide by some number, discarding the remainder
- replace a digit in the decimal representation by another one
- convert to octal and re-interpret the octal digits as decimal ones
- discard the last digit of the decimal representation

This set of operations can be applied in any order, including repetitions of the same operation, or no operation at all. The starting number is always zero.

**Part 1** asks for the sum of all reachable numbers when performing three operations.

**Part 2** asks for the sum of all reachable numbers when performing _any_ number of operations, with the restrictions that numbers with more than 4 decimal digits are ignored.


## Solution Notes

Part 1 is basically a unit test for the parser and operator implementations &ndash; which are not really fun to golf, by the way, ending up at a sea of `lambda`s.

I was fully expecting part 2's task to be about the minimum number of operations required to reach some specific result, but the kind of Breadth-First Search asked for was something refreshingly different instead.

Since most of the code is used for parsing and operator definitions anyway and the actual computations are merely a few extra lines, it made perfect sense to add a combined implementation next to the single-part ones.

* Part 1, Python: 463 bytes, <100 ms
* Part 2, Python: 480 bytes, <100 ms
* Parts 1+2, Python: 537 bytes, <100 ms
