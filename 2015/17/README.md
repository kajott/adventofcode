# [2015, Day 17: No Such Thing as Too Much](https://adventofcode.com/2015/day/17)

The input consists of a list of (typically) 20 1-to-2-digit numbers.

**Part 1** asks how many different combinations of these numbers sum to 150.

**Part 2** asks how many of these combinations use the lowest number of items from the list.


## Solution Notes

An O(2^n)-class puzzle that could have been a major headache if the problem size was large enough. Fortunately, this isn't the case, and brute force (barely) does the job here.

* Part 1, Python: 112 bytes, ~3 s
* Part 2, Python: 166 bytes, ~3 s
