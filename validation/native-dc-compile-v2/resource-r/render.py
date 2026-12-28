#!/usr/bin/env python3
import sys,json
c=json.load(sys.stdin)
print('&[')
for x in c:
 fields=['name:'+json.dumps(x['name'])]+[k+':'+str(x[k])for k in ('nodes','unknowns','terms','nnz')]+[k+':&'+str(x[k])for k in ('records','params','ptr','rows','value_bits','rhs_bits')]+[k+':'+str(x[k])for k in ('lengths','requested_bytes')]
 print('Case{'+','.join(fields)+'},')
print(']')
