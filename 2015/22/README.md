# [2015, Day 22: Wizard Simulator 20XX](https://adventofcode.com/2015/day/22)

The task describes a turn-based battle between two factions ("player" and "enemy"). Both factions have "hit points" (health); if this value reaches zero (or goes below it) during a turn, that faction has lost the battle automatically.

On the enemy's turn, it deals a constant amount of damage to the player. The puzzle input consists of the enemy's (typically) 2-digit initial hit points and the single-digit damage.

The player starts with 50 hit points. On the player's turn, they have to cast one of five possible magic spells, each of which cost some amount of "mana", of which there are initially 500:
- **Magic Missile** does 4 damage to the enemy
- **Drain** transfers 2 hit points from the enemy onto the player
- **Shield** gives the player armor for the next 6 turns; the enemy's attack damage is decreased by 7 during that time
- **Poison** deals an additional 3 damage to the enemy on each of the following 6 turns
- **Recharge** gives the player 101 extra mana on each of the following 5 turns

The Shield, Poison and Recharge spells can't be cast again while they are still running, but they can be re-cast in the same turn as they wear out.

**Part 1** asks for the minimum amount of mana that can be spent on a battle that is won by the player.

**Part 2** asks the same, but with an extra effect that causes the player to lose 1 hit point at the beginning of each of their turns.


## Solution Notes

This puzzle is about simulation of a rather complex ruleset, combined with a search algorithm. My approach is to have an queue of game states to explore, and for each state, process a single turn and generate the possible result states. The queue is sorted such that states with lower amount of mana spent are expanded first; as a result, the first visited state that represents a win for the player is the solution.

Due to the complexity, I did the puzzle in a non-golf version first. In the golf version, the whole state is represented as an 8-tuple of integers, with the following mapping:


| index | non-golf field     | description |
| ----- | ------------------ | ----------- |
| `[0]` | `mana_spent`       | amount of mana spent by the player so far |
| `[1]` | `boss_hp`          | remaining hit points of the boss |
| `[2]` | `player_hp`        | remaining hit points of the player |
| `[3]` | `mana`             | amount of mana left for the player |
| `[4]` | `turn`             | `0` = player's turn, `1` = boss's turn |
| `[5]` | `shield_timeout`   | number of turns left until the Shield spell wears out |
| `[6]` | `poison_timeout`   | number of turns left until the Poison spell wears out |
| `[7]` | `recharge_timeout` | number of turns left until the Recharge spell wears out |

Compared to part 1, part 2 is just a single additional line (and a few seconds of runtime).

* Part 1, Python: 530 bytes, ~1 s
* Part 2, Python: 547 bytes, ~5 s
