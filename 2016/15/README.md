# [2016, Day 15: Timing is Everything](https://adventofcode.com/2016/day/15)

The input consists of the descriptions of (typically) 6 "discs", numbered from `n=1` to `n=6`, each of which has a 1-to-2-digit size (`m`) and a position (`p`, between 0 and `size-1` inclusive) at the starting time. With each time step, each disc advances by one position, modulo its size.

**Part 1** asks for the first time step `t` at which `(n+p+t)%m` is zero for all discs.

**Part 2** asks the same, but with another disc of size `m=11` added.


## Solution Notes

Just some rather simple modulo arithmetic.

* Part 1, Python: 124 bytes, <100 ms
* Part 2, Python: 147 bytes, ~1 s
