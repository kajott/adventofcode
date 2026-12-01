h={}
for n in map(int,open("input.txt")):h[n]=h.get(n,0)+1
(_,a),(_,b),(_,c),*_=sorted(x[::-1]for x in h.items())
print(a*b*c)
