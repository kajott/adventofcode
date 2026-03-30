# [2016, Day 2: Bathroom Security](https://adventofcode.com/2016/day/2)

The input consists of (typically) five 400-to-600-character strings of only the letters `U` (up), `D` (down), `L` (left) and `R` (right), describing the motion of a cursor on a keypad. Movements that end up on an invalid position are ignored. At the end of each string, the button on the current position is entered on the keypad, and the next string continues where the previous one left off.

**Part 1** asks for the entered digits on a square 3x3 keypad with the digits `1` to `9`, starting at the `5` in the center.

**Part 2** asks for the entered digits on a diamond-shaped 5x5 keypad with the hexadecimal digits `1` to `D` and 12 invalid positions around the corners, starting at the `5` at the left edge.


## Solution Notes

For part 1, I made the choice to not use coordinate system, but simply four translation tables that describe which number shall be mapped to which number under the each of the four translations. This turned out to be the ideal choice, as part 2 is nearly trivial to implement with this.

* Part 1, Python: 161 bytes, <100 ms
* Part 2, Python: 177 bytes, <100 ms
