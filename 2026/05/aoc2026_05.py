import re
def P(s):
 for r,f in(('#->#',lambda p,q:lambda x:int(str(x).replace(str(p),str(q)))),('#',lambda p:lambda x:x*10+p),(r'\*#',lambda p:lambda x:x*p),('/#',lambda p:lambda x:x//p),("o",lambda:lambda x:int(oct(x)[2:])),("b",lambda:lambda x:x//10)):
  if m:=re.match(r.replace('#',r'(\d+)'),s):return f(*map(int,m.groups()))
Z=[P(s.strip('[]'))for s in open("input.txt").read().split()]
print(sum({a(b(c(0)))for a in Z for b in Z for c in Z}))
v=q={0}
while q:v|=q;q={y for y in(o(x)for x in q for o in Z)if y<1e4}-v
print(sum(v))
