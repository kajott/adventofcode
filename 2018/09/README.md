# [2018, Day 9: Marble Mania](https://adventofcode.com/2018/day/9)

The task describes operations on a circular list of numbers, starting at a single element numbered zero. This is also the "current" number initially. There are multiple "players" that operate on the list in turn.

At each round, the next player adds a number to the list, with increasing values (first 1, then 2, then 3, etc.). The insertion point is _after_ the existing number that follows the current position. The newly-inserted number is then the current position for the next iteration.

If the number to the added is a multiple of 23, a different operation is performed: Instead of adding a number, the number 7 indices _before_ the current position is removed, and the current position is set to the number following that. The number that was supposed to be added and the number that has been removed are added to the current player's "score".

The puzzle input consists of the (typically) 3-digit number of players, and the (typically) 5-digit highest number that is to be added (i.e. the length of the "game").

**Part 1** asks for the highest score of any player after running the game as described.

**Part 2** asks the same, but for a game that's 100 times as long.


## Solution Notes

This puzzle was a nicely put trap which I and certainly a lot other participants promptly fell into. The problem calls for a circular doubly-linked list, which is a variant of a standard data structure commonly taught in Computer Science courses, but with not enough real-world relevance to be included in common languages' standard libraries. (C++'s `std::list` is doubly-linked, but not circular, for example.) For small problem sizes, such a structure can be conveniently emulated using a simple array (i.e. a C-style array, a C++ `std::vector`, or a Python `list`). For part 1 of the puzzle, this works well enough. Since the input (and hence the problem size) is always the same for both parts, I had no qualms about taking this shortcut.

But then part 2 came and blow everything apart. Item insertion and deletion on arrays are _O(n)_ operations, making the whole puzzle _O(n²)_ when implemented this way. Instead of taking 100 times longer, it takes 10k times longer; too much to be manageable, let alone in a relatively slow language like Python!

So I had no other choice than to re-implement the whole thing with a *proper* circular doubly-linked list, after a frustrating failed attempt at splitting the large list into multiple smaller sub-list (i.e. a two-level tree). For whatever reason (hey, it was 7 AM and I was tired!) I made the proper implementation in C first and only "backported" it to Python later.

_(Fun fact: Juggling around with references in (doubly-)linked lists never ceases to inflict headaches, no matter how often you implemented that already!)_

The C version is more than two orders of magnitude faster than the Python version, by the way -- so much so, that part 2 in C is twice as fast as part 1 in Python (with lists)! And that's without optimization. (Optimization didn't buy me anything, as I include the compilation time in the runtime here -- sure, `gcc -O4` generates 30% faster code, but it takes twice as long to do so ...)

* Part 1, Python (array): 204 bytes, ~500 ms
* Part 2, Python (CDLL): 276 bytes, ~30 s
* Part 2, C (CDLL): 427 bytes, ~200 ms (including compilation)
