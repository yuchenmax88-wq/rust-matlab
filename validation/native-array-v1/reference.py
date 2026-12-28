#!/usr/bin/env python3
"""Independent coordinate-domain array oracle; no engine/implementation imports."""
from itertools import product
from pathlib import Path
from math import prod
import struct,json
P=Path(__file__).resolve().parent
def bits(x):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(x)))[0]
def coords(shape):
 # Enumerate column-major coordinates directly: first axis varies fastest.
 return [tuple(reversed(x))for x in product(*(range(n)for n in reversed(shape)))]
def canonical(shape):
 if 0 in shape:return [0]*len(shape)
 out=[];v=1
 for n in shape:out.append(v);v*=n
 return out
def data(n):
 a=[bits((i-11)/4)for i in range(n)]
 if n:a[0]='8000000000000000'
 if n>1:a[1]='0000000000000001'
 if n>2:a[2]='0000000000000000'
 return a
class Array:
 def __init__(self,shape):
  self.shape=list(shape);self.base_shape=list(shape);self.strides=canonical(shape);self.offset=0
  self.data=data(prod(shape));self.mapping=dict(zip(coords(shape),range(prod(shape))))
 def transform(self,shape,mapback,strides,offset):
  old=self.mapping;self.mapping={c:old[mapback(c)]for c in coords(shape)}
  self.shape=list(shape);self.strides=[0]*len(shape)if 0 in shape else strides
  self.offset=0 if 0 in shape else offset
 def apply(self,op):
  kind,*arg=op
  if kind=='permute':
   order=arg[0];shape=[self.shape[i]for i in order]
   self.transform(shape,lambda c:tuple(c[order.index(i)]for i in range(len(order))),[self.strides[i]for i in order],self.offset)
  elif kind=='slice':
   axis,start,length,step=arg;shape=self.shape.copy();shape[axis]=length
   s=self.strides.copy();s[axis]*=step
   self.transform(shape,lambda c:tuple(start+step*x if i==axis else x for i,x in enumerate(c)),s,self.offset+start*self.strides[axis])
  elif kind=='broadcast':
   shape=arg[0];old=self.shape.copy()
   self.transform(shape,lambda c:tuple(0 if old[i]==1 else x for i,x in enumerate(c)),[0 if old[i]!=v else self.strides[i]for i,v in enumerate(shape)],self.offset)
  elif kind=='reshape':
   shape=arg[0];old=coords(self.shape);new=coords(shape)
   d=dict(zip(new,old));self.transform(shape,lambda c:d[c],canonical(shape),self.offset)
  else:raise ValueError(kind)
 def record(self):
  cs=coords(self.shape);idx=[self.mapping[c]for c in cs]
  # Independently check physical locations from coordinate mapping and descriptor.
  assert all(self.offset+sum(i*s for i,s in zip(c,self.strides))==q for c,q in zip(cs,idx))
  return dict(shape=self.shape.copy(),strides=self.strides.copy(),offset=self.offset,count=len(cs),indices=idx,words=[self.data[q]for q in idx])
C=[]
def case(label,shape,ops):
 a=Array(shape);steps=[a.record()]
 for op in ops:a.apply(op);steps.append(a.record())
 C.append(dict(label=label,base_shape=shape,base_words=a.data,ops=ops,steps=steps))
case('rank0_scalar',[],[['reshape',[1,1,1]],['permute',[2,0,1]]])
case('plain_rank4',[2,2,3,2],[])
case('permutation_rank3',[2,3,4],[['permute',[2,0,1]]])
case('reverse_and_permute',[2,3,4],[['slice',1,2,3,-1],['permute',[1,2,0]],['slice',1,3,2,-2]])
case('raw_signedzero_minsub',[3,1],[['slice',0,2,3,-1]])
case('broadcast_repeated',[1,3,1],[['broadcast',[4,3,5]],['permute',[2,0,1]],['slice',1,3,2,-2]])
case('slice_then_broadcast',[4,3],[['slice',0,2,1,1],['broadcast',[5,3]]])
case('canonical_reshape',[2,3,4],[['reshape',[4,6]],['reshape',[1,2,3,4]]])
case('empty_shape',[0,3,2],[['permute',[2,0,1]],['reshape',[2,0,0,1]]])
case('slice_to_empty',[2,3],[['slice',1,3,0,1],['permute',[1,0]]])
case('broadcast_to_empty',[1,3],[['broadcast',[0,3]]])
case('rank8',[1,2,1,2,1,1,2,1],[['permute',[6,3,1,7,0,2,4,5]]])
case('identity_slice_singleton',[1,3,1],[['slice',0,0,1,1],['permute',[0,1,2]]])
def ints(xs):return '&['+','.join(map(str,xs))+']'
def vals(xs):return '&['+','.join('0x'+v for v in xs)+']'
def render():
 out=['&[']
 for c in C:
  ops=[]
  for k,*a in c['ops']:
   if k=='permute':ops.append('Op::Permute('+ints(a[0])+')')
   elif k=='slice':ops.append('Op::Slice('+','.join(map(str,a))+')')
   elif k=='broadcast':ops.append('Op::Broadcast('+ints(a[0])+')')
   else:ops.append('Op::Reshape('+ints(a[0])+')')
  steps=[]
  for r in c['steps']:steps.append('Step {shape:%s,strides:%s,offset:%d,words:%s}'%(ints(r['shape']),ints(r['strides']),r['offset'],vals(r['words'])))
  out.append('Case {label:"%s",base_shape:%s,base_words:%s,ops:&[%s],steps:&[%s]},'%(c['label'],ints(c['base_shape']),vals(c['base_words']),','.join(ops),','.join(steps)))
 out.append(']')
 return '\n'.join(out)+'\n'
if __name__=='__main__':
 (P/'reference.json').write_bytes((json.dumps(C,sort_keys=True,separators=(',',':'))+'\n').encode())
 (P/'table.rs').write_bytes(render().encode())
 print(len(C),sum(len(c['steps'])for c in C),sum(sum(s['count']for s in c['steps'])for c in C))
