B=''.join(open("input.txt").read().split())
l,f=0,1
while f:
 p={};f=0;l+=1
 for i,c in enumerate(B):
  if'?'<c:i%=l;f+=p.get(i,c)!=c;p[i]=c
print(l)
