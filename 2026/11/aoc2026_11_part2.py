def L(s,t):
 while s and s[-1][0]>t:s.pop()
 if s:
  a,b=s.pop();b=min(b,t)
  if b>a:s+=[(a,b)]
def G(s,t):
 while s and s[0][1]<=t:del s[0]
 if s:
  a,b=s.pop(0);a=max(a,t)
  if b>a:s[:0]=[(a,b)]
s=[(2026,2027)]
for l in[*open("input.txt")][::-1]:
 l=l.split();n=[((z:=int(l[2]))-b+1,z-a+1)for a,b in s[::-1]]if'+'<l[3]else[(a-(z:=int(l[4])),b-z)for a,b in s]
 if len(l)>8:
  t=int(l[8]);[L(s,t+1),G(n,t+1)]if'='<l[7]else[G(s,t),L(n,t)];n+=s+[(1e20,0)];n.sort();s=[];a,b=n[0]
  for u,v in n:
   if u>b:s+=[(a,b)]*(b>a);a,b=u,v
   b=max(b,v)
 else:s=n
print(sum(b-a for a,b in s))
