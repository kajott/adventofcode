# [2017, Day 10: Knot Hash](https://adventofcode.com/2017/day/10)

The task describes an algorithm that operates on a circular list, initially set to the numbers 0 to 255, a "current position" in this list, and a "skip size" value, both starting at 0.

On this list, an operation is defined that takes a length value _N_ (between 0 and 255, inclusive) as an input. It reverses the order of the _N_ elements starting at (and including) the current position, then it advances the current position by _N_ plus the current skip size. Finally, the skip size is incremented by 1.

The input consists of 16 8-bit numbers.

**Part 1** asks for the state of the list after performing this operation with the length values from the input.

For part 2, the algorithm is extended to a hashing algorithm. The length values are the bytes from the input, with a fixed sequence of 5 numbers appended. To compute a hash, the entire operation (including the 5 appended numbers) is to be performed 64 times. Finally, the bytes of the hash are computed by XOR'ing groups of 16 numbers from the list together, resulting in 16 output bytes (or 32 hex digits), independent of the input string length.

**Part 2** asks for the hash of the input, interpreted as a raw ASCII string instead of the 16 human-readable numbers is contains.


## Solution Notes

The most complicated thing of this puzzle is correctly keeping track of the current list state after all the movement and rotation, and correctly interpreting the misleading wording of part 2 that jumps back and forth between examples.

* Part 1, Python: 170 bytes, <100 ms
* Part 2, Python: 253 bytes, <100 ms
