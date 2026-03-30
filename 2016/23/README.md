# [2016, Day 23: Safe Cracking](https://adventofcode.com/2016/day/23)

The input consists of a (typically) 26-instruction program for a virtual machine with 4 integer registers (`a`...`d`, all initialized to zero) and 5 instructions: `cpy x y` copies register or value `x` into register `y`, `inc x` and `dec x` increment or decrement a register, `jnz x y` increases the program counter by `y` (prior to incrementing) iff `x` is nonzero, and `tgl x` modifies ("toggles") the instruction at relative address `x` (which can be a register or an immediate).

Toggling an instruction performs the following operations:
- `inc` becomes `dec`
- `dec` and `tgl` become inc
- `jnz` becomes `cpy`, and vice-versa
- toggling an instruction outside of the program area is a NOP
- if toggling produces an invalid instruction (like a `cpy` with an immediate target argument), that instruction is executed as a NOP

**Parts 1 and 2** ask for the value in register `a` after the program terminates, when initializing register `a` with values 7 and 12, respectively.


## Solution Notes

This puzzle is based on a very weird kind of self-modifying code that makes reverse-engineering harder than it needs to be. Unfortunately, understanding what the code does *is* required to solve part 2, because the problem size is almost 100k times as large as it was for part 1. In the end it turns out to compute <span style="color:silver;background:silver;">the factorials of 7 or 12</span>, plus a fixed offset that's encoded as two constants in the code<span style="color:silver;background:silver;">, multiplied together</span>. So the only sane way to solve part 2 is to grab these constants (it's generally the two largest numbers in the input code) and perform the computation on the host side.

* Part 1, Python: 367 bytes, <100 ms
* Part 2, Python: 100 bytes, <100 ms
