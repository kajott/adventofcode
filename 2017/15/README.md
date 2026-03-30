# [2017, Day 15: Dueling Generators](https://adventofcode.com/2017/day/15)

The input consists of the 3-digit seed of two linear congruential pseudo-random number generators. At each step, the generators are updated using the formula `x = (x * N) % 0x7FFFFFFF`, with `N` being a 5-digit constant that's different between the two generators.

**Part 1** asks how often the lowest 16 bits of the generators match when simulating 40,000,000 steps.

For part 2, only certain results of the generators are considered as valid: One requires 2 clear LSBs, the other requires 3. If an invalid number is encountered in a generator, the next step is computed immediately instead of comparing both generator's results.

**Part 2** asks how often the lowest 16 bits of the generators match when simulating for 5,000,000 pairs of valid numbers.


## Solution Notes

A straightforward simulation task. The many iterations take their time; I'm not aware of any tricks that can speed the process up significantly, other than rewriting the code in a compiled language.

* Part 1, Python: 154 bytes, ~10 s
* Part 2, Python: 195 bytes, ~8 s
