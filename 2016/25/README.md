# [2016, Day 25: Clock Signal](https://adventofcode.com/2016/day/25)

The input consists of a (typically) 30-instruction program for a virtual machine with 4 integer registers (`a`...`d`, all initialized to zero) and 5 instructions: `cpy x y` copies register or value `x` into register `y`, `inc x` and `dec x` increment or decrement a register, `jnz x y` increases the program counter by `y` (prior to incrementing) iff `x` is nonzero, and `out x` outputs value `x`.

The task asks for the lowest initial value of register `a` that causes the program to output an infinitely repeating stream of alternating values `0` and `1`.


## Solution Notes

A frustrating reverse engineering puzzle -- or so I thought. In fact, the real enlightenment came (after fixing a bug in my emulator) when observing the output patterns: It's just a bit-reversed 12-bit binary number repeated over and over again. This number, in turn, is the product of two constants right at the beginning of the code, plus the value of register `a`. In other words, the task is to take a 12-bit number that consists of an alternating bit pattern (i.e. `0xAAA`) and subtract the input's constant from it.

* Part 1, Python: 114 bytes, <100 ms
