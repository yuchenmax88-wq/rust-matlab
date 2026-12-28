import sys,json
sys.stdout.reconfigure(newline="\n")
x=json.load(sys.stdin)
print('&[')
for c in x['large_diagonal']:
 print('Large{n:'+str(c['recipe']['n'])+',pattern:'+str(list(bytes.fromhex(c['pattern_sha256'])))+',plan:'+str(list(bytes.fromhex(c['expected']['4']['plan_sha256'])))+'},')
print(']')
