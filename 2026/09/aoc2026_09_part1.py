E=k=enumerate
M=[[*r.strip()]+['#']for r in open("input.txt")]
M+=[['#']*len(M[0])]
while k:
 k=0
 for y,r in E(M):
  for x,c in E(r):
   if"."==c:
    t,r,b,l,T,R,B,L,n,o,p,q=(a in b for a,b in zip([M[y-1][x],M[y][x+1],M[y+1][x],M[y][x-1]]*3,("#-LJ #|LF #-F7 #|7J 7F| 7J- LJ| LF- . . . .".split())))
    e={d for k,d in zip((L*R,T*B,t*l,t*r,b*l,b*r,l*r,t*b,T*R,R*B,B*L,L*T),"-|F7LJ|-LF7J")if k}
    if e:M[y][x]=k={*e}.pop()
print(sum(dict(zip("|-F7LJ",(2,3,5,7,11,13))).get(c,0)*(y+1000*x+1)for y,r in E(M)for x,c in E(r)))
