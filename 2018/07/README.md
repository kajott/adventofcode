# [2018, Day 7: The Sum of Its Parts](https://adventofcode.com/2018/day/7)

The input consists of (typically) 100 dependencies in the form of "step X must be finished before step Y begins". Steps are labeled with single letters.

**Part 1** asks for the order in which the steps must be performed to satisfy the constraints, with tie breaking in alphabetical order.

**Part 2** asks for the amount of time required to perform all the steps, under the assumptions that there are 5 parallel workers and that each step takes 60 seconds plus the index its letter in the alphabet (i.e. `A` takes 61 seconds, `Z` takes 86 seconds).


## Solution Notes

The first part was reasonably easy to solve, but the second part caused me a few headaches. In the end, I had a strange off-by-one error: For the simple scenario in the example, my code produced the correct answer, but for the actual puzzle input, the result was exactly one too much. I still don't understand what the problem is.

* Part 1, Python: 246 bytes, <100 ms
* Part 2, Python: 408 bytes, <100 ms
