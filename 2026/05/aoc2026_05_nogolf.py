#!/usr/bin/env python
import itertools
import re

class OpBase:
    def __init__(self, a: int = 0, b: int = 0):
        self.a = a
        self.b = b

class OpNone(OpBase):
    def __call__(self, x: int) -> int:
        return x

class OpAppend(OpBase):
    regex = r'(\d+)$'
    def __call__(self, x: int) -> int:
        return x * 10 + self.a

class OpMultiply(OpBase):
    regex = r'\*(\d+)$'
    def __call__(self, x: int) -> int:
        return x * self.a

class OpDivide(OpBase):
    regex = r'/(\d+)$'
    def __call__(self, x: int) -> int:
        return x // self.a

class OpReplace(OpBase):
    regex = r'(\d+)->(\d+)$'
    def __init__(self, a: int, b: int):
        self.a = str(a)
        self.b = str(b)
    def __call__(self, x: int) -> int:
        return int(str(x).replace(self.a, self.b))

class OpOct(OpBase):
    regex = r'oct$'
    def __call__(self, x: int) -> int:
        return int(oct(x)[2:])

class OpBksp(OpBase):
    regex = r'bksp$'
    def __call__(self, x: int) -> int:
        return x // 10

OpClasses = [OpAppend, OpMultiply, OpDivide, OpReplace, OpOct, OpBksp]

def parse_op(s: str):
    s = s.strip("[]")
    for op in OpClasses:
        if m := re.match(op.regex, s):
            return op(*map(int, m.groups()))
    raise SyntaxError(f"unrecognized op '{s}'")

if __name__ == "__main__":
    ops = list(map(parse_op, open("input.txt").read().split()))

    reachable = set()
    for a,b,c in itertools.product(ops + [OpNone()], repeat=3):
        reachable.add(a(b(c(0))))
    print(sum(reachable))

    reachable = set()
    queue = {0}
    while queue:
        reachable |= queue
        new = { op(x) for x in queue for op in ops }
        queue = { x for x in new if x < 10000 } - reachable
    print(sum(reachable))
