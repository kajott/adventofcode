# [2026, Day 3: Foggy Forest](https://adventofcode.com/2026/day/3)

The input consists of a (typically) 140x140 grid, sparsely populated with objects.

**Part 1** asks how many quadruples of objects form perfect axis-aligned squares.

**Part 2** asks the same, except that the squares do not need to be axis-aligned.


## Solution Notes

The obvious trick here is to not actually scan for quadruples, but just pairs of points, then compute the remaining two points from the first ones and check if these are also in the map. Easy.

Pythons `itertools.permutations` comes to mind for finding all the pairs, but in practice, this turned out to be more code than just rolling the equivalent two nested `for` loops by hand, and it was also surprisingly *a lot* slower.

For part 1, the runtime-optimal data structure is a list of rows, where each entry contains a set describing where there are objects on that row. I tried to golf the code quite a bit, but always ended up with the same size, so I decided to keep the least obfuscated version.

For part 2, then, I was back to my trusty old sets of complex numbers, which are once again the perfect match for the task at hand. Even better: the code turned out significantly smaller than part 1's! So much so that implementing part 1 in part 2's terms (which is just a single additional check) is actually more efficient in terms of space, albeit an order of magnitude slower.

* Part 1, Python (list of sets): 182 bytes, <100 ms
* Part 1, Python (set of complex numbers): 161 bytes, ~250 ms
* Part 2, Python (set of complex numbers): 153 bytes, ~500 ms
