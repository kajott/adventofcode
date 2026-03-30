# [2018, Day 24: Immune System Simulator 20XX](https://adventofcode.com/2018/day/24)

This task revolves around a battle simulation between two factions.

The input describes the properties of the (typically) 10 unit groups per faction. Each unit group comes with a 2-to-4-digit unit count, a 4-to-5-digit hit point number, a list of attack types against which the unit group is weak (i.e. receives double damage) or immune, and a description of the attack it can deal itself: the attack type, how much damage it deals, and an "initiative" number. There are (typically) 5 different types of attacks.

Each round of the battle consists of two phases.

In the first phase, each unit group selects a target for attack, based on how many damage it could deal. (There are several tie-breaking rules which are out of scope for this brief description.) A group can only be targeted by one other group; to resolve ambiguities, the order in which the targets are chosen is well defined.

In the second phase, the planned attacks are carried out, in order of decreasing initiative. The hit points are not modified, only the unit counts are decreased.

The battle ends when one of the factions lost all its units.

**Part 1** asks for the total number of remaining units of the winning faction.

For part 2, one of the factions is supposed to get a "boost", which is a number that's added to the attack damage of all of this faction's units.

**Part 2** asks for the total number of remaining units of the boosted faction at the minimum boost that causes this faction to win.


## Solution Notes

This puzzle is superficially very similar to [day 15's](../15), except that it significantly less complex and requires less algorithm knowledge. In the end, all that needs to be done is write the rules down as code and let the simulation run. There are still some fine details that can easily be overlooked, and parsing the input file is quite laborious, but there's really nothing special about it.

Still, the complexity of the task description made me write a non-golf version first and shrink it down later, into one common implementation for both parts. Since I use lists instead of classes in golf, keeping track of the various fields in the group list can be a little frustrating. Here's the key (mainly for my own reference):

| index | non-golf field | description |
| ----- | -------------- | ----------- |
| `[0]` | `-initiative`  | initiative (negative because it's used as a sort key at one point) |
| `[1]` | `team`         | 0 = Infection, 1 = Immune System |
| `[2]` | `units`        | number of units in the group |
| `[3]` | `hp`           | unit hit points |
| `[4]` | `modifiers`    | dictionary of attack type score modifiers (value 0 = immune, 2 = weak) |
| `[5]` | `attack`       | attack type |
| `[6]` | `damage`       | how many damage an attack deals |
| `[7]` | `target`       | reference to the attack target group |
| `[8]` | `not targeted` | whether the group is available as an attack target |

Indices 7 and 8 are reset after every round of the battle.


* Parts 1+2, Python: 839 bytes, ~5 s
