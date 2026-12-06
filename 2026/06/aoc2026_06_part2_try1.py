L,G=len,{}
for a,*b in(map(int,l.replace('-',',').split(','))for l in open("input.txt")):
 for c in b:G[c]=G.get(c,set())|{a};G[a]=G.get(a,set())|{c}
C=[k for k in G if L(G[k])<3][0]
M={C:0};n=[*G[C]][0];p=1;r=[(0,C),(0,n)]
while L(G[n])>2:M[n]=p;p+=1;n=[k for k in G[n]if(L(G[k])<4)*(1-(k in M))][0];r+=[(0,n)]
M[n]=p
while r:
 r=[(s,k)for _,s in r for k in G[s]if not k in M]
 for s,k in r:M[k]=M[s]+1j
for e in(1,-1,1j,-1j):
 for c in(0,1):
  p,a,b,c=(e*(p*c+p.conjugate()*(1-c))for p in(M[2026],M[1],M[2],M[3]));d={47+30j-a,29+59j-b,56+35j-c}
  if L(d)<2:p+=d.pop();print(f"{int(p.real)},{int(p.imag)}")
