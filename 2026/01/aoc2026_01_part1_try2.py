h={}
for n in map(int,open("input.txt")):h[n]=h.get(n,0)+1
*_,(_,a),(_,b),(_,c)=sorted(x[::-1]for x in h.items())
print(a*b*c)
