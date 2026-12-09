E=enumerate;Z=k=zip
M=[[*r.strip()]+['#']for r in open("input.txt")]
M+=[['#']*len(M[0])]
def W(x,y,u,v):
 while 1:
  x+=u;y+=v;c=M[y][x]
  if"."==c:return x,y
  if c in"L7":u,v=v,u
  if c in"JF":u,v=-v,-u
while k:
 k=0
 for y,r in E(M):
  for x,c in E(r):
   if"."==c:
    t,r,b,l,T,R,B,L,n,o,p,q=(a in b for a,b in Z([M[y-1][x],M[y][x+1],M[y+1][x],M[y][x-1]]*3,("#-LJ #|LF #-F7 #|7J 7F| 7J- LJ| LF- . . . .".split())))
    e={d for k,d in Z((L*R,T*B,t*l,t*r,b*l,b*r,l*r,t*b,T*R,R*B,B*L,L*T),"-|F7LJ|-LF7J")if k}
    if not e:
     e,u,v={d for k,d in Z((L*n,L*p,L*o,R*n,R*p,R*q,T*q,T*o,T*p,B*q,B*o,B*n),"J7-LF-JL|7F|")if k},R-L,B-T
     for w in[*e]:M[y][x]=w;e-={*[*w]*(W(x,y,u,v)==W(x+u,y+v,-u,-v))};M[y][x]="."
     if len(e)>1:e=""
    if e:M[y][x]=k={*e}.pop()
for r in M[:-1]:print("".join(dict(Z("F7|LJ-#.","┌┐│└┘─⬤·"))[c]for c in r[:-1]))
print(sum(dict(Z("|-F7LJ",(2,3,5,7,11,13))).get(c,0)*(y+1000*x+1)for y,r in E(M)for x,c in E(r)))
