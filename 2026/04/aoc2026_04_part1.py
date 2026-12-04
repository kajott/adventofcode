R=0
for B in open("input.txt"):
 l,f=0,1
 while f:
  p={};f=0;l+=1
  for i,c in enumerate(B):
   if'?'<c:i%=l;f+=p.get(i,c)!=c;p[i]=c
 R+=l
print(R)
