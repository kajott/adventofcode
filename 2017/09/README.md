# [2017, Day 9: Stream Processing](https://adventofcode.com/2017/day/9)

The input consists of a (typically) 13000-character string containing many curly brackets (`{`, `}`), exclamation marks (`!`), angle brackets (`<`, `>`) and commas (`,`), interspersed with several random letters and quotation marks.

The syntax of the string is defined to consist of nested groups enclosed by curly brackets, which then in turn contain zero or more other groups, separated by commas. Everything between a left angle bracket (`<`) and the next right angle bracket (`>`) is to be ignored. Inside the ignored parts, any character following an exclamation mark (`!`) is to be disregarded; in particular, the sequence `!>` does *not* terminate a run of ignored characters, unless prefixed with another `!`.

**Part 1** asks to add up the nesting levels of all remaining groups in the string.

**Part 2** asks for the number of characters inside the ignored parts, excluding all `!`'s and the immediately following character.


## Solution Notes

A rather easy puzzle that can employ regular expressions to do most of the heavy lifting -- so much so, that part 2 is even simpler to do than part 1.

* Part 1, Python: 143 bytes, <100 ms
* Part 2, Python: 109 bytes, <100 ms
