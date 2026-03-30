# [2018, Day 19: Go With The Flow](https://adventofcode.com/2018/day/19)

The task describes a virtual machine, an extension of the one used in [day 16](../16). It has 6 registers and 16 three-operand instructions. Most instructions come as pairs or tiples with one instruction reading both source operands from registers (`r`/`rr` suffixes), and others taking one of the source operands as an immediate argument (`i`/`ir`/`ri` suffixes). The instructions are addition (`addr`/`addi`), multiplication (`mulr`/`muli`), bitwise AND and OR (`banr`/`bani`/`borr`/`bori`), move / load immediate (`setr`/`seti`; ignores the second source operand), and testing for greater-than and equality (`gtrr`/`gtir`/`gtri`/`eqrr`/`eqir`/`eqri`). A line at the beginning of a program indicates which of the six registers contains the program counter; this register reads as the address of the current instruction, and if written, is causes the machine to jump to the instruction at the indicated address *plus 1*. The initial value of all registers is zero.

The input consists of a (typically) 36-instruction program, with each instruction consisting of a mnemonic opcode and three numbers as operands.

**Part 1** asks for the value of a specific register after execution of the program.

**Part 2** asks the same, but with different initial register values, causing the program to run much longer.


## Solution Notes

This is one of the puzzles where part 1 is a simple simulation (that nevertheless runs quite long) and part 2 cranks up the problem size into ridiculous territory. The twist here is that you really need to understand what the program does, either by watching it work or plain reverse engineering it. I chose the first approach: tracing all writes to the result register reveals that the code is gradually adding numbers to it. The pattern wasn't clear at first, but it turns out to be a simple <span style="color:silver;background:silver;">sum-of-divisors</span> computation. The input parameter of this is kept in a register all the time, so my solution is to let the simulation run for a few dozen cycles to let it compute the parameter, grab that from the register bank (it's generally the largest value), and perform the actual computation in host code. With this trick, part 2 actually runs faster than a plain simulation of part 1, and part 1 would run in less than 30 milliseconds. The main computation could be optimized further, but at that point, I didn't bother.

Note that this puzzle isn't really amenable to code golf, since the opcodes need to be declared somewhere, which takes up more than half of the whole program size.

* Part 1, Python (plain simulation): 661 bytes, ~3 s
* Part 2, Python (host computation): 704 bytes, ~1 s
