# [2016, Day 21: Scrambled Letters and Hash](https://adventofcode.com/2016/day/21)

The input consists of (typically) 100 instructions on how to modify a string of lowercase letters. The instructions have the form "swap letter X with letter Y", "swap position N with position M", "rotate left/right N steps", "reverse positions N through M", "move position N to position M" (= remove from N, insert at index M), or "rotate based on position of letter X", which determines the index N of letter X and rotates the string `N + ((N < 4) ? 1 : 2)` times. All indexes are zero-based.

**Part 1** asks to apply the instructions on the input string `abcdefgh`.

**Part 2** asks to apply the _inverse_ of the entire transform on another specific anagram of the same eight letters.


## Solution Notes

Part 1 is unremarkable from the puzzle point of view, but quite interesting to make minimal.

Part 2 is not as hard as is first seems: Most operations are their own inverse, others are trivially reversible, only one (`rotate based on position of letter`) is a bit tricky. In the end, I implemented it using a fixed translation table based on the eight possible positions of the pivot element.

* Part 1, Python: 410 bytes, <100 ms
* Part 2, Python: 417 bytes, <100 ms
