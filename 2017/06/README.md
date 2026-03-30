# [2017, Day 6: Memory Reallocation](https://adventofcode.com/2017/day/6)

The input consists of a list of 16 1-to-2-digit numbers.

A "redistribution" operation is defined as finding the highest number N, setting it to zero, and incrementing the following N entries in the (cyclic) list by 1.

**Part 1** asks how many consecutive redistribution operations have to be carried out until the list ends up in a state that was already encountered before.

**Part 2** asks for the length of the cycle that has been detected in part 1.


## Solution Notes

A rather straightforward simulation-style puzzle without any real surprises.

* Part 1, Python: 199 bytes, <100 ms
* Part 2, Python: 235 bytes, <100 ms
