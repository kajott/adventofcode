# [2015, Day 14: Reindeer Olympics](https://adventofcode.com/2015/day/14)

The input consists of a list of (typically) 9 contestants in a race, along with their sprint speed, how long they can keep that speed in a sprint, and how long they need to rest between sprints. A race lasts 2503 time units.

**Part 1** asks for the distance that the winning contestant travelled at the end of the race.

**Part 2** asks for the winning contestant's score, whereby 1 point is awarded for the leading contestant at each time step. If there are ties, multiple contestants are awarded points.


## Solution Notes

A nice closed-form solution can be found for part 1, making it (almost) a one-liner. Even though part 2 explicitly calls for tick-by-tick simulation, using this closed-form solution is still a net win in the golfing sense.

* Part 1, Python: 122 bytes, <100 ms
* Part 2, Python: 203 bytes, <100 ms
