S,P,D=[0],{0:0},{"N":-1j,"E":1,"W":-1,"S":1j}
for c in open("input.txt").read():
 if c in D:q=S[-1]+D[c];P[q]=min(P[S[-1]]+1,P.get(q,1E9));S[-1]=q
 if c in"|)":S.pop()
 if c in"(|":S+=[S[-1]]
print(max(P:=P.values()))
print(sum(l>999 for l in P))
