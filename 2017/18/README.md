# [2017, Day 18: Duet](https://adventofcode.com/2017/day/18)

The input consists of a (typically) 40-instruction program for a virtual machine with 26 signed integer registers (`a`...`z`) and 7 instructions: send a value, receive a value, load a register, update a register by adding, multiplying or computing a modulo, and relative jump if a value is greater than zero. All source operands can either be registers or signed immediates.

**Part 1** asks for the last value sent from the program. For this part (and only there), the semantics of the "receive" instruction are changed: It's a no-op if the destination register is zero, and terminates the program if the destination register is nonzero.

**Part 2** asks how many times a value is sent when simulating **two** concurrent instances of the program, identified by the initial value of one of the registers. The instances are connected with each other via the send/receive mechanism. When both programs run into a receive instruction with no pending data, the simulation terminates.


## Solution Notes

A straightforward simulation puzzle, but the wording needs to be followed very closely. For example, I spent a long time debugging simply because I misread that the `rcv` instruction is no longer conditional in part 2.

* Part 1, Python: 355 bytes, <100 ms
* Part 2, Python: 548 bytes, ~200 ms
