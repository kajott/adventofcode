# [2026, Day 1: Dusty Shed](https://adventofcode.com/2026/day/1)

The input consists of (typically) 2000 three-digit numbers.

**Parts 1 and 2** ask for the three most and least common numbers, respectively.


## Solution Notes

Histogramming is already quite a complex task for a day-1 puzzle, but
thankfully, Python has exactly what's needed in the form of `collections.Counter`,
and even rolling a custom implementation isn't totally out of the question,
albeit it's roughly 15% longer.

* Part 1, Python (`collections.Counter`): 110 bytes, <100 ms
* Part 2, Python (`collections.Counter`): 112 bytes, <100 ms
* Part 1, Python (manual histogramming):  127 bytes, <100 ms
* Part 2, Python (manual histogramming):  127 bytes, <100 ms
