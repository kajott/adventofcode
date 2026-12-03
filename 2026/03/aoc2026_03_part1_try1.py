R,E=0,enumerate;M=[{x for x,c in E(r)if'#'==c}for r in open("input.txt")]
for y,r in E(M):
 for i,a in E(o:=sorted(r)):
  for b in o[i+1:]:z=y+b-a;R+=z<len(M)and{a,b}<=M[z]
print(R)
