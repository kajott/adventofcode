# [2017, Day 7: Recursive Circus](https://adventofcode.com/2017/day/7)

The input describes a directed graph with (typically) 1400 nodes, identified by random 6-letter names. Each node has a 2-to-6 digit weight and is connected to 0 to 7 other nodes.

The puzzle description implicitly mentions that the graph is supposed to be a tree.

**Part 1** asks for the root node of the tree.

Part 2 describes that the weights are cumulative: Each node effectively has its own weight plus the weight of all its children. Furthermore, each node's children are supposed to have the same cumulative weights. One of the nodes, however, has a wrong weight that causes this condition to be violated.

**Part 2** asks for the weight that the incorrect node would have to have in order to fulfill the condition again.


## Solution Notes

Part 1 is quite easy (you can even ignore the weights altogether), part 2 requires some wrapping your head around what exactly is requested. Initially, I just detected imbalances while traversing the tree and output the weight of the majority of the children -- that's not sufficient! The question is rather to which value the base weight of the outlier child needed to be adjusted. This required some more nested table lookups -- `table1[table2[table3[0][1]][0]]` is quite something, isn't it?

* Part 1, Python: 128 bytes, <100 ms
* Part 2, Python: 383 bytes, <100 ms
