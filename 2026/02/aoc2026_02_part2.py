x=d=0;P=sorted(-"-oygbvr".index(c)for c in open("input.txt").read().strip())
for n in P:d+=(-n-x)%6 or 6;x=-n
print(d)
