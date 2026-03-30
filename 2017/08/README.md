# [2017, Day 8: I Heard You Like Registers](https://adventofcode.com/2017/day/8)

The input consists of (typically) 1000 instructions that modify named integer variables identified by random 1-to-3-letter names. All variables start at zero. All instructions have the same form: They increment or decrement a variable by a signed 3-digit value if some other (or the same) variable fulfills a comparison (in C syntax, i.e. `<` / `<=` / `==` / `>=` / `>` / `!=`) with another signed 3-digit value.

**Part 1** asks for the largest value in any of the variables after executing all the instructions.

**Part 2** asks for the largest value in any of the variables at any point in time _while_ executing the instructions.


## Solution Notes

A refreshingly simple puzzle, the most complicated part of which is parsing the input. The meat of the parse-and-execute loop fits into a mere three Python statements (`for`>`if`>`+=`).

* Part 1, Python: 291 bytes, <100 ms
* Part 2, Python: 303 bytes, <100 ms
