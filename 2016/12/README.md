# [2016, Day 12: Leonardo's Monorail](https://adventofcode.com/2016/day/12)

The input consists of a (typically) 23-instruction program for a virtual machine with 4 integer registers (`a`...`d`, all initialized to zero) and 4 instructions: `cpy x y` copies register or value `x` into register `y`, `inc x` and `dec x` increment or decrement a register, and `jnz x y` increases the program counter by `y` (prior to incrementing) iff `x` is nonzero.

**Part 1** asks for the value of register `a` after running the program.

**Part 2** asks the same, but initializing register `c` to 1 instead of 0.


## Solution Notes

A simple simulation task that takes quite a lot of time to run, especially for part 2. An experimental transpiler that converts the "assembunny" code into C can compute each part's result in less than 100 milliseconds -- that is, *including* the transpilation and C compilation steps!

* Part 1, Python: 270 bytes, ~500 ms
* Part 2, Python: 275 bytes, ~20 s
