# [2018, Day 21: Chronal Conversion](https://adventofcode.com/2018/day/21)

The task describes a virtual machine, the same as used in [day 19](../19). It has 6 registers and 16 three-operand instructions. Most instructions come as pairs or tiples with one instruction reading both source operands from registers (`r`/`rr` suffixes), and others taking one of the source operands as an immediate argument (`i`/`ir`/`ri` suffixes). The instructions are addition (`addr`/`addi`), multiplication (`mulr`/`muli`), bitwise AND and OR (`banr`/`bani`/`borr`/`bori`), move / load immediate (`setr`/`seti`; ignores the second source operand), and testing for greater-than and equality (`gtrr`/`gtir`/`gtri`/`eqrr`/`eqir`/`eqri`). A line at the beginning of a program indicates which of the six registers contains the program counter; this register reads as the address of the current instruction, and if written, is causes the machine to jump to the instruction at the indicated address *plus 1*. The initial value of all registers is zero, except for one, which acts as the program input.

The input consists of a (typically) 36-instruction program, with each instruction consisting of a mnemonic opcode and three numbers as operands.

**Part 1** asks for the input number that causes the program to terminate the quickest.

**Part 2** asks for the input number that causes the program to terminate the _slowest_, but without ending up in an infinite loop.


## Solution Notes

Yet another reverse engineering puzzle, flavored with infuriatingly misleading wording in the questions.

In the end, it boils down to first find out what the program actually does with register `0`. In this case, it generates a sequence of numbers, compares it to the register, and terminates if it matches. So, for the first part of the puzzle, it's all about letting it run until the first such comparison, and noting the value of the reference register.

For part 2, the task is to find out that the sequence repeats and answer with the last reference value *before* the cycle. This can be done in simulation too, but it takes minutes to compute the necessary 10k-ish iterations.

The more elegant (yet hacky) solution is thus to reverse-engineer the algorithm (which is a variant of <span style="color:silver;background:silver;">a linear congruential pseudo-random number generator</span>) and run it at native speed, which is what I did. It just grabs the user-specific parameter from the input file (under the assumption that it's within a reasonably large range), and then goes on to produce the result in a blink of an eye and in a "tweetable" amount of code.

* Part 1, Python (host computation): 130 bytes, <100 ms
* Part 2, Python (host computation): 195 bytes, <100 ms
