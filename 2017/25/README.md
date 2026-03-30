# [2017, Day 25: The Halting Problem](https://adventofcode.com/2017/day/25)

The task describes a classical Turing machine, with an infinite tape storing bits and a "cursor" that operates on them. The machine has (typically) 6 states.

The input contains the "program" of the machine: The initial state, a (typically) 8-digit cycle count, and instructions to execute for each of the 6 states. Instructions are always of the form "if the current value is 0, write the value X, move one slot left/right, continue with state Y", and the same for the case when the current value is 1.

The task asks for the number of '1' bits on the tape after running the program on an initially empty (all-zeros) tape.


## Solution Notes

The most complicated part of this puzzle is parsing the input; the actual simulation is just a single line.

* Part 1, Python: 292 bytes, ~5 s
