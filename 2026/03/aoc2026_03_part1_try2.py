E=enumerate;M={y*1j+x for y,r in E(open("input.txt"))for x,c in E(r)if'#'==c};O=[*M]
print(sum(M>{a+d,b+d}for i,a in E(O)for b in O[:i]if(d:=(b-a)*1j).real==0))
