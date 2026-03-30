# [2018, Day 15: Beverage Bandits](https://adventofcode.com/2018/day/15)

The input consists of a (typically) 32x32 grid consisting of open space, obstacles, and a few cells containing "goblins" and "elves".

The task revolves about a complex turn-based battle simulation between the goblin and elf units. Each unit starts with 200 hit points and an attack power of 3. In each round of the simulation, the units take turns; the order in which they do that is raster-scan order of the original unit positions at the start of the round.

To attack an enemy, a unit must stand right next to it in one of the four cardinal directions.

If a unit is not directly next to an enemy, it begins its turn with a move. To do so, it determines which cells around each enemy are reachable, and selects the closest one (with tie-breaking by raster-scan order). It then moves one step towards this spot; if there are multiple paths, the destination cell with lowest index in raster-scan order is chosen. It only moves one cell per turn.

After moving, or if the unit started its turn right next to an enemy unit, it attacks the enemy with the fewest hit points (with tie-breaking by raster-scan order) and decrements the enemy's hit points by its attack power. If the enemy ends up with 0 or less hit points, it dies and is removed from the grid.

**Part 1** asks for the number of rounds and the sum of hit points of the remaining units after a full simulation until only units of one of the two factions are left.

**Part 1** asks the same, but with increasing the attack power of the elves by the minimal amount with which they don't lose any unit during the battle.


## Solution Notes

This is an extraordinarily complex and extremely frustrating puzzle. Not because it's hard to find a good algorithm (standard [A* search](https://en.wikipedia.org/wiki/A*_search_algorithm) will do the job fine), but because it's a lot of laborious work and because of the intricate rules that have to be followed to the letter. If even the slightest thing is a bit off, the simulation may diverge heavily from the reference. The provided test cases cover some of the fine points, but not all.

This time, I did not write the implementation in the usual code golf style; I needed much more expressiveness and debugging facilities to preserve my sanity. That's why there's a "non-golf" version here that even has some rudimentary visualization. The compact version has been ported from this, and even then it's over 1 kilobyte. Furthermore, it didn't make much sense to provide a separate solution for parts 1 and 2 here, as they would share 99% of the code; only the outer simulation loop would be slightly different.

* Parts 1+2, Python: 1071 bytes, ~20 s
