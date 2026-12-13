# [2026, Day 11: Sprawling Warehouse](https://adventofcode.com/2026/day/11)

The input consists of (typically) 180 instructions how to modify a single variable, the "accumulator". Each instruction is either "add constant" or "subtract from constant", and can be made conditional using a greater-than or less-than comparison against a constant. All variables and constants are signed integers.

**Part 1** asks for the result of the computations, starting at some specific value.

**Part 2** asks how many different start values would lead to some specific result.


## Solution Notes

Part 1 is just straightforward execution without any remarkable obstacles.

My expectation for part 2 was an introduction of some kind of looping mechanism and then asking for the result after a ridiculous number of iterations, turning this into a reverse engineering puzzle. The _actual_ task, however, it quite different and arguably more interesting.

Obviously, the solution for part 2 is to run the program and its operations in reverse, keeping track of all possible values that would lead to the desired result at the end. However, this isn't the entire story: My naive implementation using Python sets of integer numbers became quite slow at roughly half the program already, and was killed by the kernel for excessive memory consumption at around the two-thirds mark, where every additional instruction already took several seconds to compute.

So, tracking individual numbers isn't a viable way to solve this. However, analysis shows that the numbers in the set tend to cluster into longer runs of successive values though, so turning the logic into tracking of _ranges_ is the way to go here. The actual implementation of this is a quite finicky, as there are myriad of ways to fudge things up with subtle off-by-one errors.

I traded roughly 50% of runtime performance for a few bytes of size savings by having the "only keep values larger than X" function repeatedly delete elements from the beginning of a list instead of tracking the new start and only deleting once.

* Part 1, Python: 149 bytes, <100 ms
* Part 2, Python: 581 bytes, ~350 ms
