from heapq import*
P,E,X,T=1,enumerate,((0,1),(0,-1),(1,0),(-1,0)),tuple
for s in open("input.txt").read().split("\n\n"):
 M,R,S=set(),[],[]
 for y,r in E(s.split()):
  for x,c in E(r):p=(x,y);R+=[p]*(c=='@');S+=[p]*(c>'R');M|={*[p]*(c>'#')}
 S,t,D=T(S),0,{};q={*S}
 while q:
  D|={p:t for p in q};t+=1
  q={(x+u,y+v)for x,y in q for u,v in X}&M-{*D}
 q,b=[(max(D[p]for p in R),0,T(R))],{T(R):0}
 while q:
  s,t,r=heappop(q);t+=1
  if r==S:P*=t-1;break
  for u,v in X:
   z=T(((x+u,y+v)if(x+u,y+v)in M else(x,y))for x,y in r)
   if t<b.get(z,1E9):b[z]=t;heappush(q,(max(D[p]for p in z)+t,t,z))
print(P)
