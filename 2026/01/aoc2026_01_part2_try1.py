from collections import*
*_,a,b,c=(n for n,f in Counter(map(int,open("input.txt"))).most_common())
print(a*b*c)
