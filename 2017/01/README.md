# [2017, Day 1: Inverse Captcha](https://adventofcode.com/2017/day/1)

The input is a cyclic list of (typically) 2200 single-digit numbers.

**Part 1** asks to add up all numbers that are identical to the following number.

**Part 2** asks to add up all numbers that are identical to the number halfway around the list.


## Solution Notes

A very straightforward task, further facilitated by the fact that Python's array indexing operator has natural wrap-around behavior for negative indexes.

* Part 1, Python: 93 bytes, <100ms
* Part 2, Python: 100 bytes, <100ms
