# [2015, Day 13: Knights of the Dinner Table](https://adventofcode.com/2015/day/13)

The task revolves around finding the optimal seating arrangement on a circular table with (typically) 8 persons.

The input consists of a full Nx(N-1) matrix describing how many "happiness units" each person would gain or lose when sitting next to every other person.

**Part 1** asks for the total cumulative happiness that an ideal arrangement would produce.

**Part 2** asks the same, but with one additional person that has zero happiness units in all relations to all people.


## Solution Notes

A nice and interesting puzzle. (There's really nothing more I can say about it without going into boring implementation details.)

* Part 1, Python: 287 bytes, ~150 ms
* Part 2, Python: 298 bytes, ~1.5 s
