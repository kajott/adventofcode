# [2017, Day 4: High-Entropy Passphrases](https://adventofcode.com/2017/day/4)

The input consists of (typically) 512 lines containing (typically) 4 to 11 random 3-to-7-letter "words".

**Part 1** asks how many lines do not contain any word twice.

**Part 2** asks the same, but considers any anagrams of the same letters to be equal as well.


## Solution Notes

A rather unremarkable puzzle. I implemented it using sorting and comparing adjacent elements instead of using a `set` or `dict`. For part 2, the letters in the words themselves are simply sorted too before comparing.

* Part 1, Python: 115 bytes, <100 ms
* Part 2, Python: 132 bytes, <100 ms
