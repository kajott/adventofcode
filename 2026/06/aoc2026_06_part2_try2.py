G={}
for a,*b in(map(int,l.replace('-',',').split(','))for l in open("input.txt")):
 for c in b:G[c]=G.get(c,set())|{a};G[a]=G.get(a,set())|{c}
C=[k for k in G if len(G[k])<3];D=[{s:0}for s in C]
for d in D:
 q={*d};t=0
 while q:
  t+=1;q={n for k in q for n in G[k]}-{*d}
  for k in q:d[k]=t
A,B=D[::2+(D[2][c:=C[0]]>D[3][c])];N=B[c]
M={k:(x:=(N+A[k]-B[k])/2)+1j*(A[k]-x)for k in G}
for e in(1,-1,1j,-1j):
 for c in(0,1):
  p,a,b,c=(e*(p*c+p.conjugate()*(1-c))for p in(M[2026],M[1],M[2],M[3]));d={47+30j-a,29+59j-b,56+35j-c}
  if len(d)<2:p+=d.pop();print(f"{int(p.real)},{int(p.imag)}")
