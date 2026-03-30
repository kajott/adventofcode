# [2018, Day 16: Chronal Classification](https://adventofcode.com/2018/day/16)

The task describes a virtual machine with 4 registers and 16 three-operand instructions. Most instructions come as pairs or tiples with one instruction reading both source operands from registers (`r`/`rr` suffixes), and others taking one of the source operands as an immediate argument (`i`/`ir`/`ri` suffixes). The instructions are addition (`addr`/`addi`), multiplication (`mulr`/`muli`), bitwise AND and OR (`banr`/`bani`/`borr`/`bori`), move / load immediate (`setr`/`seti`; ignores the second source operand), and testing for greater-than and equality (`gtrr`/`gtir`/`gtri`/`eqrr`/`eqir`/`eqri`). The initial value of all registers is zero.

The input consists of (typically) 800 sets of test vectors, each specifying the state of the registers before and after executing an instruction, and the instruction itself, encoded as four numbers. The mapping of the opcodes (first number) to the instructions is unspecified.

The input also contains a (typically) 900-instruction test program, again with each instruction specified as four numbers.

**Part 1** asks how many of the test vectors are not uniquely identifiable as matching exactly one of the instructions.

**Part 2** asks for the value in one of the registers after the test program ran.


## Solution Notes

The puzzle itself is rather straightforward, but parsing the input and resolving the operations is slightly non-trivial, so I opted for a non-golf implementation first and derived the minimal programs from there. Still, they are relatively large, because the 16 `lambda`s that execute the instructions take up quite some space, especially since the full `lambda` and parameter specification must be repeated ever time.

* Part 1, Python: 631 bytes, <100 ms
* Part 2, Python: 812 bytes, <100 ms
