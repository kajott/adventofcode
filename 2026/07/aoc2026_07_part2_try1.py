from z3 import*
S,M=Solver(),{}
def V(n):
 if(n in M)-1:M[n]=(Real(n+"x"),Real(n+"y"))
 return M[n]
A,P=S.add,lambda x:map(int,x.split(','))
for l in open("input.txt"):
 a,b,c,d,*e=l.split();x,y=V(a)
 if"@">d:u,v=P(d);A(x==u,y==v)
 else:
  i,j=V(e[-1])
  if"f"<d:u,v=P(c);A(x==u+i,y==v+j)
  else:u,v=V(d);A(u-x==x-i,v-y==y-j)
S.check();x,y=V("X");m=S.model()
print(f"{m[x]},{m[y]}")
