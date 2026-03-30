# [2015, Day 7: Some Assembly Required](https://adventofcode.com/2015/day/7)

The input consists of a description of (typically) 340 logical operations on 16-bit unsigned integers identified by random 1-to-2-letter varaible names. Each operation is either one of the binary operations `AND`, `OR`, `RSHIFT` and `LSHIFT`, or a unary `NOT`, or a constant number assignment.

**Part 1** asks for the eventual value of variable `a`.

**Part 2** asks the same, but with the variable `b` initialized to part 1's result instead of the original value from the input.


## Solution Notes

A nice straightforward ~~simulation~~ evaluation puzzle, the only caveat of which is that a cache for already evaluated wires is required to get acceptable performance.

In the golf version, I tried to define the operators as `lambda`s in a dictionary, but a plain `if` cascade turned out to be smaller than that. It also doesn't make much sense to split the implementation into two parts, as the only major difference is an additional line for part 2.

* Parts 1+2, Python: 419 bytes, <100 ms
