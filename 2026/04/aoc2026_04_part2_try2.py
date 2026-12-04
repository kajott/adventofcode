B,l=''.join(open("input.txt").read().split()),1
while any(1<len({*B[i::l]}-{"?"})for i in range(l)):l+=1
print(l)
