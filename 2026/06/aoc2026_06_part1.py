G={}
for a,*b in(map(int,l.replace('-',',').split(','))for l in open("input.txt")):
 for c in b:G[c]=G.get(c,set())|{a};G[a]=G.get(a,set())|{c}
while G:
 for r in[k for k in G if len(G[k])<4]:
  for o in G[r]:G[o]-={r}
  del G[r]
print(o)
