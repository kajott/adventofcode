# [2015, Day 21: RPG Simulator 20XX](https://adventofcode.com/2015/day/21)

The task describes a turn-based battle between two factions ("player" and "enemy"). Both factions have "damage" and "armor" scores, as well as "hit points" (health). At each turn, the attacker decreases the defender's hit points by the difference of the attacker's damage and the defender's armor, but at least by 1. If the defender's hit points reach zero or below, the attacker wins the battle. The "player" ist the first to attack.

The input consists of the enemy's stats, i.e. (typically) single-digit damage and armor scores and (typically) 2-to-3-digit hit points.

The player starts with 100 hit points and 0 damage and armor, but before the battle, they can spend virtual currency in a shop to obtain objects that improve the stats: five types of "weapons" improve damage to varying degrees, five types of "armor" improve armor, six types of "rings" can improve either. Each item comes with an associated (constant) cost. The player is required to buy exactly one weapon and can opt to buy at most one armor and at most two (distinct) rings.

**Part 1** asks for the lowest cost that needs to be invested so the player still wins the battle.

**Part 2** asks for the highest cost that could be invested so the player still _loses_ the battle.


## Solution Notes

This is one of these puzzles where following the description to the letter is very important. I spent a considerable amount of time debugging part 2 until I noticed that I didn't allow the player to have no base armor ...

A full simulation of the battles isn't necessary, as each attack deals a constant amount of damage. It all boils down to a simple division and a comparison.

The real fun in code golf for this puzzle is encoding the shop inventory in a compact way.

* Part 1, Python: 335 bytes, <100 ms
* Part 2, Python: 334 bytes, <100 ms
