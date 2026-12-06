# [2026, Day 6: Obscured Airfield](https://adventofcode.com/2026/day/6)

The task describes a regular, fully populated, square 2D grid of graph nodes that have an ID and coordinates each. Each node is connected to its (up to) four neighbors in the cardinal directions.

The input consists of (typically) 1600 node IDs along with a list of other node IDs each node is connected to.

**Part 1** asks for the ID of the node in the center of the grid.

**Part 2** asks for the coordinates of a specific node, given the coordinates of three other nodes.


## Solution Notes

For part 1, an algorithm that continually removes nodes at the edges and corners of the graph until only one node is left does the trick.

Part 2 is quite the beast.
I first though about a full search that tries each permutation of the neighbors of each node, but I didn't even start implementing that, as it became clear that this isn't feasible in terms of complexity.

My next idea was to just compute the Manhattan distance between the reference nodes and the target node using BFSes and search for an intersection. This didsn't work out either, because I didn't get a unique result, but an entire diagonal line segment of possible results. The correct value was among them of course, but I didn't know which one it was.

So I had no choice but to actually establish preliminary coordinates for all the nodes in the graph, and then match them up with the three reference points. There are only eight different orientations for the mapping between preliminary and "real" coordinates, so it's easiest to just try them all. Only one of them will give a consistent result for the offset between the two coordinate system's origins, and by applying that on the transformed preliminary coordinate of the query node, you get the result.

There are two principal ways to establish the coordinates.
My first approach was to search one corner (i.e. a node with only two neighbors) and then walk along the edge (i.e. a chain of connected nodes with three neighbors each) until another corner is reached. This row is then the y=0 row. The next row can be reconstructed by looking for neighbor nodes of the current row; for each node, only one neighbor will have no coordinates assigned yet. The row loop is then repeated until the entire graph is painted with coordinates.

The other approach, which turned out to be a bit smaller, is using BFSes to compute distance matrices from the corner nodes for the entire graph. Using the distances from two adjacent corners, the coordinates can be reconstructed with a bit of simple math.

* Part 1, Python: 239 bytes, <100 ms
* Part 2, Python (line sweep): 608 bytes, <100 ms
* Part 2, Python (two corners): 589 bytes, <100 ms
