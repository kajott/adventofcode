S,*r=(l.split()[-1]for l in open("input.txt"));A,B=map(int,r)
L=A+B;N=0
while len(S)<L:N+=1;S+=S[N-1:N-1+N][::-1]
print(S[A-1:A+B-1])
