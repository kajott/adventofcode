# [2015, Day 23: Opening the Turing Lock](https://adventofcode.com/2015/day/23)

The input consists of a (typically) 50-instruction program for a virtual machine with two unsigned integer registers (`a` and `b`, initialized to zero) and six instructions: `hlf`, `tpl` and `inc` set a register `r` to `r/2`, `r*3` and `r+1`, respectively; `jmp` is a relative jump with a signed immediate offset; `jie` and `jio` are conditional jumps if a register `r` is even (`jie`) or equal to one (`jio`).

**Parts 1 and 2** ask for the value in register `b` after the program terminates when being initialized with `a=0` and `a=1`, respectively.


## Solution Notes

A simulation puzzle without any unpleasant surprises.

* Part 1, Python: 276 bytes, <100 ms
* Part 2, Python: 276 bytes, <100 ms
