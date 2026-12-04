# [2026, Day 4: Perilous Pier](https://adventofcode.com/2026/day/4)

The input consists of (typically) 4000 strings of 1 to 8 random lowercase letters and question marks.

The goal is to find the minimum length of a pattern that, when repeated infinitely, matches all letters in a string, with the question marks acting as wildcards.

**Part 1** asks for the sum of the minimum pattern lengths of all strings.

**Part 2** asks for the pattern length of a single string, formed by concatenating all strings of the input.


## Solution Notes

It's relatively simple once you get the hang of it: Brute-force assume ever-increasing lengths and check if the letter constraints fit a pattern of that length without collisions.

My initial solution was based on entering the given characters into a dictionary and checking for collisions. That worked fine, albeit is was quite slow in part 2, if only because I wasn't willing to spend 12 bytes for an `if f:break` that would speed up things more than tenfold.

Later, I became aware of an alternate approach that's even faster and much more compact too: If there's a valid sequence of length _L_, every _L_'th character in the string must be either identical or a question mark. This is very easy to write down using Python's slice syntax and sets.

* Part 1, Python (dictionary collision): 149 bytes, <100 ms
* Part 2, Python (dictionary collision): 150 bytes, ~5 s
* Part 1, Python (slices and sets): 113 bytes, <100 ms
* Part 2, Python (slices and sets): 114 bytes, <100 ms
