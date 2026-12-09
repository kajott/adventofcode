S,*n=(l.split()[-1]for l in open("input.txt"));A,B=map(int,n);A+=int(1e14);R=""
for i in range(A-1,A+B-1):
 while(i:=i-len(S))>0:i=2*(n:=int((2*i+.25)**.5+.5))-2-i+(n*n-n)//2
 R+=S[i]
print(R)
