# [2015, Day 10: Elves Look, Elves Say](https://adventofcode.com/2015/day/10)

The input consists of a string of (typically) 10 digits. Digits are usually low, between 1 and 3.

The task is about the [look-and-say sequence](https://en.wikipedia.org/wiki/Look-and-say_sequence), i.e. a number like `311` is read as "one (`1`) `3`, two (`2`) `1`s" and thus transformed into the number `1321`.

**Parts 1 and 2** asks for the _length_ of the resulting sequence after applaying the look-and-say transform 40 and 50 times, respectively.


## Solution Notes

There are two basic ways to implement this: regular expressions (which is compact, but slow) and doing the Run-Length Encoding "by hand" (which is much longer, but also faster). For part 1, I used the former approach, and for part 2, the latter (and even then, it takes *really* long to compute). Both ways work for both parts of the puzzle though; just replace the constant `40` by `50` or vice-versa.

* Part 1, Python: 121 bytes, ~700 ms
* Part 2, Python: 133 bytes, ~6 s
