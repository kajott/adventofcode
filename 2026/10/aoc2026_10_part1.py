E,P=enumerate,1
for s in open("input.txt").read().split("\n\n"):
 M,R,S=set(),[],[]
 for y,r in E(s.split()):
  for x,c in E(r):p=1j*y+x;M|={*[p]*(c>'#')};R+=[p]*(c=='@');S+=[p]*(c>'R')
 s=0
 for r in R:
  v=q={r};t=0
  while not q&{*S}:t+=1;v|=q;q={p+d for p in q for d in(1,-1,1j,-1j)}&M-v
  s+=t
 P*=s
print(P)
