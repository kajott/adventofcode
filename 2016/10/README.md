# [2016, Day 10: Balance Bots](https://adventofcode.com/2016/day/10)

The task describes a facility of multiple numbered "bots". Each bot can hold one numbered "chip". As soon as it receives a second chip, it sorts the two chips by number and sends the lower and higher chip to two different destinations, which can either be another bot or a numbered output slot.

The input consists of the instructions for the (typically) 210 bots, plus (typically) 20 assignments which numbers are sent to which bots initially.

**Part 1** asks for the number of the bot that processes a specific combination of two chips.

**Part 2** asks for the product of the numbers put into ouputs 0, 1 and 2.


## Solution Notes

The puzzle description is quite vague, but fortunately, there are no nasty pitfalls -- the puzzle just works as one would expect.

My implementation uses a shared "namespace" for bots and outputs; the latter simply have negative indices, which puts them at the end of the Python list I use to keep track of which bot currently has which chips.

* Part 1, Python: 320 bytes, <100 ms
* Part 2, Python: 336 bytes, <100 ms
