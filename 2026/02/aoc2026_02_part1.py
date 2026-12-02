x=d=0
for c in open("input.txt").read().strip():n="roygbv".index(c);d+=(n-x)%6 or 6;x=n
print(d)
