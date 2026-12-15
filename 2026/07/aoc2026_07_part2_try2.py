R=range
i,v=0,{"X":0}
def V(n):
 if(n in v)-1:v[n]=len(v)
 return v[n]
P=lambda x:[*map(int,x.split(','))]
m=[{-1:P(c),V(a):1,V(e[0]):-1}if"f"<d else{-1:[0,0],V(a):2,V(d):-1,V(e[1]):-1}if"b"<c else{-1:P(d),V(a):1}for a,b,c,d,*e in map(str.split,open("input.txt"))]
N,M=len(m),len(v)
m=[[r.get(c,0)for c in R(M)]+r[-1]for r in m]
for j in R(M):
 v=m[p:=max(R(i,N),key=lambda k:abs(m[k][j]))][j]
 if v:
  m[p],m[i]=m[i],[x/v for x in m[p]]
  for k in R(N):
   if(n:=m[k][j])*(i-k):m[k]=[x-n*v for v,x in zip(m[i],m[k])]
  i+=1
x,y=m[0][M:];print(f"{x:.0f},{y:.0f}")
