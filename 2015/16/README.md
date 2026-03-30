# [2015, Day 16: Aunt Sue](https://adventofcode.com/2015/day/16)

The input consists of a list of 500 numbered objects, each with an inventory of three named items, each with some 1-to-2-digit quantity. Each object can contain additional additional items of other types, but only three of them are known quantities.

The puzzle description contains a static list of sought-after quantities for all of the 10 possible item types.

**Part 1** asks for the number of the object that matches the desired quantities.

**Part 2** asks the same, but the matching rules are changed: For two specific item types, the relation is changed from "equals" to "greater than", and for two others, it's changed to "less than".


## Solution Notes

A nice matching puzzle which can be solved with a single (but complex) set of nested generator expressions. Part 2 just replaces exact matching with sets. Bounded sets are sufficient, because object counts for the aunts rarely go into the double-digits, so "anything between `4` and `98`" is a good enough representation of "anything above `3`" here.

* Part 1, Python: 264 bytes, <100 ms
* Part 2, Python: 327 bytes, <100 ms
