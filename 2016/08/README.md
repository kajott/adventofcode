# [2016, Day 8: Two-Factor Authentication](https://adventofcode.com/2016/day/8)

The input consists of (typically) 200 drawing instructions on an fixed 50x6-pixel screen. There are three different instructions: In `rect WxH`, `W` and `H` specify the size of a rectangle in the upper-left corner of the screen that shall be set. `rotate row x=A by B` shifts all pixels in row `A` cyclically right by `B` pixels. There is also a `rotate column` instruction that works the same, but shifting down vertically. Coordinates start at zero.

**Part 1** asks for the number of set pixels after running the entire program.

**Part 2** asks for the letters the screen spells out after running the program.


## Solution Notes

One might be tempted to only count the `rect` instructions for part 1, but since some of the pixels may already be active when the command is issued, a full implementation of all commands is required for part 1 too. At that point, it doesn't make any sense to separate the parts at all, as part 2's result is a necessary byproduct of part 1.

To save space, I implemented column rotations by transposing the screen, applying a row rotation (which is nicely done with Python's list slicing syntax) and transposing back.

* Parts 1+2, Python: 321 bytes, <100 ms
