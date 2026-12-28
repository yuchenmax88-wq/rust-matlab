#!/usr/bin/env python3
"""Frozen synthetic raw words and logical shape/reference, independent of E."""
import struct,json,sys
bits=lambda v:struct.unpack('<Q',struct.pack('<d',v))[0]
base=[bits(-0.0) if i==0 else bits((i-11)/8) for i in range(24)]
# Original shape [2,3,4], i (axis0) fastest; after permute [2,0,1],
# reverse k and select singleton j=1, broadcast j to 5.
mapidx=[i+2+6*(3-k) for j in range(5) for i in range(2) for k in range(4)]
assert len(mapidx)==40
long=[bits(-0.0) if i==0 else bits((i-256)/16) for i in range(513)]
ref={'base':{'shape':[2,3,4],'words':base},'composed':{'shape':[4,2,5],'indices':mapidx,'words':[base[i] for i in mapidx],'work':200,'chunks':[40]},'reverse':{'shape':[513,1],'input_words':long,'words':long[::-1],'work':2052,'chunks':[256,256,1],'authorizations':[1024,1024,4]},'rank8':{'shape':[1,1,1,1,1,1,1,2],'words':[bits(-0.),bits(1.25)],'work':20},'rank0':{'shape':[],'words':[bits(-0.)],'work':2},'empty':{'shape':[0,7,1],'words':[],'work':0}}
sys.stdout.buffer.write((json.dumps(ref,sort_keys=True,separators=(',',':')) + '\n').encode('utf-8'))
