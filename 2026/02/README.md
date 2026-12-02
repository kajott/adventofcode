# [2026, Day 2: Fulminating Farmland](https://adventofcode.com/2026/day/2)

The input consists of a (typically) 1000-character string formed from six different letters.

The task describes a fixed ever-repeating sequence of these letters. Each letter of the input advances the position in this sequence to the next occurrence of that latter.

**Part 1** asks for the final position in the repeating sequence after processing the input string.

**Part 2** asks for the maximum position in the repeating sequence that can be reached by rearranging the letters in the input string.


## Solution Notes

Some fun with modular arithmetics; the condition that a distance of 0 counts as 6 is a small inconvenience, but nothing to worry about.

Part 2 could also be solved very elegantly with histograms, but in terms of code size, that wouldn't be a win at all compared to the obvious "sort the input and run it as usual" approach, so I didn't pursue this route any further.

An interesting observation is that this puzzle only works in a meaningful way because (at least) one of the six letters is completely missing from every contestant's input. If that wasn't the case, the result would always be `6 * len(input) - 5`.

* Part 1, Python: 97 bytes, <100 ms
* Part 2, Python: 119 bytes, <100 ms
