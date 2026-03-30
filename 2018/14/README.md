# [2018, Day 14: Chocolate Charts](https://adventofcode.com/2018/day/14)

The task describes an algorithm for growing a list of single-digit numbers.

The list starts with the entries 3 and 7. There are two cursors, initially positioned at these two entries. At each iteration, the sum of the values under the cursors is added, digit by digit, to the list. (The first step would thus add a 1 and 0, because 3+7=10.) Then, the cursors advance by as many steps as the value under them reads, _plus one_. (After the first step, this is 4 and 8 steps, respectively.) The cursors wrap around to the start of the list when hitting the end.

The input consists of a single (typically) 6-digit number.

**Part 1** asks for the 10 digits starting at the index specified by the input number.

**Part 2** asks for the index in the sequence where the digit sequence of the input number occurs for the first time.


## Solution Notes

A rather straightforward puzzle. I implemented part 1 with Python lists, but switched to strings for part 2 to leverage the `str.find` function. The important thing here is to only search for the puzzle input at the *end* of the recipe; there's no point in searching through the whole string all over again, as the it doesn't ever change.

For fun (and because the Python version is rather slow), I also made a C implementation that's naturally around 50 times faster.

* Part 1, Python: 158 bytes, ~400 ms
* Part 2, Python: 177 bytes, ~20 s
* Part 2, C: 314 bytes, ~500 ms
