D,M,P,T=[],[],{},"SHOVEL"
C=lambda x:complex(*map(int,x.split(',')))
for l in open("input.txt"):
 a,b,c,d,*e=l.split()
 if"f"<d:D+=[(a,e[0],C(c))]
 elif"b"<c:M+=[(a,d,e[1])]
 else:P[a]=C(d)
while(T in P)-1:
 for a,b,d in D:
  if b in P:P[a]=P[b]+d
 for c,a,b in M:
  if(a in P)*(b in P):P[c]=(P[a]+P[b])/2
print(str(P[T]).replace("+",",").strip("(j)"))
