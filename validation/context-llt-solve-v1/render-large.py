import json,sys
sys.stdout.reconfigure(newline="\n")
x=json.load(sys.stdin);print('&[')
for c in x:
 print('Large{'+','.join(k+':'+(str(c[k]).lower()if k=='band'else str(c[k]))for k in ('n','m','f','u','scale','threshold','band','patch','energy16'))+','+','.join(k+':'+str(list(bytes.fromhex(c[k])))for k in ('pattern','plan','source','factor'))+'},')
print(']')
