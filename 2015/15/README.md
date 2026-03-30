# [2015, Day 15: Science for Hungry People](https://adventofcode.com/2015/day/15)

The input consists of a list of (typically) 4 "ingredients", each of which is assigned signed one-digit scores in 5 categories.

The goal is to come up with a distribution of 100 items across the ingredients.

**Part 1** asks to find the distribution that maximizes the product of four out of the five categories.

**Part 2** asks the same, but with the additional constraint that the fifth category must match a certain fixed target value.


## Solution Notes

I opted for a recursive solution to enumerate all possible combinations.

Summing up the total properties is effectively a matrix-vector product; however, clamping the results to zero is really necessary, because otherwise the product ("total score") might get bogus values if exactly two or four properties are negative.

The difference between part 1 and part 2 is very small: For part 2, simply force a recipe's score to zero if the calorie sum is not exactly 500.

* Part 1, Python: 253 bytes, ~1 s
* Part 2, Python: 263 bytes, ~1 s
