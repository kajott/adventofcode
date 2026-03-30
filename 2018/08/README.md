# [2018, Day 8: Memory Maneuver](https://adventofcode.com/2018/day/8)

The input consists of a list of (typically) 18000 numbers between 0 and 11.

The number sequence describes a hierarchical tree. Each node starts with two numbers: The number of child nodes, and the number of metadata entries. These are followed by the indicated number of child nodes, and finally the indicated number of metadata items.

**Part 1** asks for the sum of all metadata items in the tree.

For part 2, the concept of a node's _value_ is introduced. The value of a node without children is the sum of its metadata items, as usual. For nodes without childern, the value is the sum of the values of the child nodes whose indices are specified by the metadata items (1-based). Invalid indices yield 0, and indices can occur multiple times.

**Part 2** asks for the value of the root node.


## Solution Notes

This was a refreshingly simple and straightforward puzzle for a change. Nothing particular to report here.

* Part 1, Python: 163 bytes, <100 ms
* Part 2, Python: 232 bytes, <100 ms
