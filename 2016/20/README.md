# [2016, Day 20: Firewall Rules](https://adventofcode.com/2016/day/20)

The input consists of (typically) 1000 ranges of numbers between 0 and 2<sup>32</sup>-1.

**Part 1** asks for the lowest number that's not part of any of these ranges.

**Part 2** asks how many numbers are not part of any of the ranges.


## Solution Notes

Both parts require coming up with a good first idea for an algorithm, which took me some time. Conveniently, the solution for part 2 can be built upon the solution for part 1.

I was really surprised of just how restrictive the "blacklist" is ...

* Part 1, Python: 127 bytes, <100 ms
* Part 2, Python: 179 bytes, <100 ms
