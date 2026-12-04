R=0
for B in open("input.txt"):
 l=1
 while any(1<len({*B[i::l]}-{*"?\n"})for i in range(l)):l+=1
 R+=l
print(R)
