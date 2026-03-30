# [2017, Day 24: Electromagnetic Moat](https://adventofcode.com/2017/day/24)

The input consists of (typically) 55 pairs of 1-to-2-digit numbers.

The task is about arranging these pairs to chains where the second number of one pair matches the first number of the next pair. Pairs may be flipped. Not all pairs need to be used. The chain has to start with the number 0.

**Part 1** asks for the highest sum of numbers that can be achieved with a chain formed by the pairs listed in the input.

**Part 2** asks for the sum of numbers in the _longest_ possible chain.


## Solution Notes

Fearing that this would be one of the puzzles where lots of complex optimizations are necessary, I started with a non-golf implementation. However, it turned out that a simple brute-force search works just fine, and runtime is acceptable even after sacrificing half of the speed in favor of smaller code.

* Part 1, Python: 210 bytes, ~5 s
* Part 2, Python: 259 bytes, ~5 s
