S,*n=(l.split()[-1]for l in open("input.txt"));A,B=map(int,n);A+=int(1e14)
def C(i):i-=len(S);return S[i]if i<0 else C(2*(n:=int((2*i+.25)**.5+.5))-2-i+(n*n-n)//2)
print("".join(C(i)for i in range(A-1,A+B-1)))
