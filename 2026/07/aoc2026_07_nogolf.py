#!/usr/bin/env python3

input_file = "input.txt"
targets = ("SHOVEL", "X")

def dump_matrix(mat, cols = None, title: str = ""):
    if title: print(title + ":")
    if cols:
        print("   " + "".join(c.rjust(7) for c in cols))
    for row in mat:
        print("  | " + " ".join(f"{x:6.1f}" for x in row[:-2]) + " | " + " ".join(f"{x:8.1f}" for x in row[-2:]) + " |")
    print()

if __name__ == "__main__":
    # parse rules
    fixed_rules: list[tuple[str, int,int]]      = []  # (name, x,y)
    delta_rules: list[tuple[str, str, int,int]] = []  # (a, b, x,y)
    midpt_rules: list[tuple[str, str,str]]      = []  # (c, a, b)
    for line in open(input_file):
        line = line.split()
        if line[2] == "at":
            fixed_rules.append((line[0], *map(int, line[3].split(',',))))
        if line[3] == "from":
            delta_rules.append((line[0], line[4], *map(int, line[2].split(','))))
        if line[2] == "between":
            midpt_rules.append((line[0], *line[3::2]))
    #print(len(fixed_rules) + len(delta_rules) + len(midpt_rules), "rules")

    # generate preliminary matrix (actually a dictionary)
    var2col = {t: i for i,t in enumerate(targets)}
    def getcol(name):
        if not name in var2col:
            var2col[name] = len(var2col)
        return var2col[name]
    pre_matrix = [{None:[x,y], getcol(p):1} for p, x,y in fixed_rules] \
               + [{None:[x,y], getcol(p):1, getcol(q):-1} for p, q, x,y in delta_rules] \
               + [{None:[0,0], getcol(c):2, getcol(a):-1, getcol(b):-1} for c, a, b in midpt_rules]
    col2var = {i: name for name, i in var2col.items()}
    col2var = [col2var[i] for i  in range(len(col2var))]
    assert len(var2col) == len(col2var)

    # expand to full NxM matrix
    N = len(pre_matrix)
    M = len(var2col)
    mat = [[row.get(c, 0) for c in range(M)] + row[None] for row in pre_matrix]
    #dump_matrix(mat, col2var, title="initial")

    # turn matrix into a diagonal matrix
    i = j = 0
    while i < N and j < M:
        p = max(range(i, N), key=lambda k: abs(mat[k][j]))
        v = mat[p][j]
        if not v:
            pass  # no pivot -> skip column
        else:
            # swap and normalize
            mat[p], mat[i] = mat[i], [x / v for x in mat[p]]
            # make all other rows zero at this column
            for k in range(N):
                n = mat[k][j]
                if n and i != k:
                    mat[k] = [x - n * v for v, x in zip(mat[i], mat[k])]
            #dump_matrix(mat, col2var, title=f"after row {i} column {j}")
            i += 1
        j += 1
    #dump_matrix(mat, col2var, title="result")

    # find results
    for i, target in enumerate(targets):
        try:
            j = var2col[target]
        except KeyError:
            print(target, "not found")
            continue
        print(",".join(map(str,map(int,mat[i][M:]))))
