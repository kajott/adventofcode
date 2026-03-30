# [2017, Day 5: A Maze of Twisty Trampolines, All Alike](https://adventofcode.com/2017/day/5)

The input consists of a list of (typically) 1000 signed 1-to-3-digit numbers. There is a current index, starting at the first number.

At each time step, the number at the current index is incremented by one, and the index is incremented by the _old_ value of the number.

**Part 1** asks how many time steps there are until the current index moves outside of the list.

**Part 2** asks the same, but with changed rules: instead of always increasing the current number, it is _decreased_ if it was greater than or equal to 3.


## Solution Notes

A rather trivial puzzle. The run time for part 2 is only barely acceptable though :)

* Part 1, Python: 102 bytes, ~100 ms
* Part 2, Python: 112 bytes, ~10 s
