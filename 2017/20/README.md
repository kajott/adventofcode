# [2017, Day 20: Particle Swarm](https://adventofcode.com/2017/day/20)

The input consists of (typically) 1000 4-digit signed 3D positions, 3-digit signed 3D velocities and 2-digit signed accelerations of objects in discrete 3D space.

At each time step, each objects' velocity is incremented by its acceleration, and the position is incremented by the (already updated) velocity.

**Part 1** asks which of the objects is closest to the origin in the long term.

**Part 2** asks how many objects are left in the long term if objects that have the same position after a time step "collide" and are removed.


## Solution Notes

This puzzle requires some guessing as to what constitutes long-term stability, i.e. from which point in time on all remaining particles are diverging from each other. I decided not to bother and simply simulate a few hundred steps, which works just fine.

* Part 1, Python: 210 bytes, ~350 ms
* Part 2, Python: 290 bytes, ~350 ms
