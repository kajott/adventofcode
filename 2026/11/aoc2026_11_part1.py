I,A=int,2026
for l in open("input.txt"):
 l=l.split()
 if 9>len(l)or(A>I(l[8])if'='<l[7]else A<I(l[8])):A=A+I(l[4])if'-'>l[3]else I(l[2])-A
print(A)
