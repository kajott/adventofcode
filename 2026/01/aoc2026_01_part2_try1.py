from collections import*
a,b,c=(n for n,f in Counter(map(int,open("input.txt"))).most_common()[-3:])
print(a*b*c)
