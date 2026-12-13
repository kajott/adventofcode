from heapq import*
Z,C,R,E,D,S=1E20,range,{},enumerate,{},str.split
for r in S(open("input.txt").read(),"\n\n\n"):
 r,q,m=S(r,"\n\n");r=S(r,'"')[1];R[r]=S(q);m=S(m);N=len(m);H=N//2;P,e,m=[(H,0),(N-1,H),(H,N-1),(0,H)],[],{(x,y)for y,r in E(m)for x,c in E(r)if'#'<c}
 for p in P:
  d={};q={p};t=0
  while q:d|={p:t for p in q};t+=1;q={p for x,y in q for p in((x+1,y),(x-1,y),(x,y+1),(x,y-1))}&m-{*d}
  e+=[[d.get(p,Z)for p in P]]
 D[r]=[e]
for l in C(9):
 for r in R:
  e=[]
  for p,x,y in((2,H,-1),(3,N,H),(0,H,N),(1,-1,H)):
   d,q={},[(-1,p,x,y)]
   while q:
    t,p,x,y=heappop(q);w=(p,x,y)
    if t<d.get(w,Z):
     d[w]=t;x+=[0,1,0,-1][p];y+=[-1,0,1,0][p];p=p+2&3
     if(0<=x<N)*(0<=y<N):
      for n in C(4):heappush(q,(t+1+D[R[r][y][x]][l][p][n],n,x,y))
   e+=[[d.get((p,*P[p]),Z)for p in C(4)]]
  D[r]+=[e]
print(D["T"][-1][3][1])
