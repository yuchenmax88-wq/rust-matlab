#!/usr/bin/env python3
"""Render independent public synthetic fixtures, not product output."""
import json, struct
from fractions import Fraction
from pathlib import Path
P=Path(__file__).resolve().parent
def num(s):return f'0x{struct.unpack("<Q",struct.pack("<d",float(Fraction(s))))[0]:016x}'
def seq(xs):return '['+', '.join(map(str,xs))+']'
def bits(xs):return '&['+', '.join(num(x) for x in xs)+']'
d=json.loads((P/'expected.json').read_text())
rows=['&[']
for c in d['cases']:
 records=[v for rec in c['records'] for v in rec]
 rows.append('    Dc2Case {')
 for key,val in [('name',f'"{c["name"]}"'),('nodes',str(c['nodes'])),('n',str(c['n'])),('nnz',str(c['M'])),('devices',str(c['devices'])),('terms',str(c['terms'])),('records','&'+seq(records)),('parameters',bits(c['parameters'])),('x','None' if c['x'] is None else 'Some('+bits(c['x'])+')'),('restart',str(c['restart'])),('expected',f'"{c["expected"]}"'),('index','None'if c['index'] is None else 'Some('+str(c['index'])+')'),('source_bytes',seq(c['source_bytes'])),('compiled_bytes',seq(c['compiled_bytes'])),('roles',seq(c['roles'])),('lengths',seq(c['lengths'])),('gmres',seq(c['gmres'])),('d1_peak',str(c['d1_peak'])),('d2_peak',str(c['d2_peak'])),('csc_work',str(c['csc_work']))]:
  rows.append(f'        {key}: {val},')
 rows.append('    },')
rows.append(']')
(P/'dc2-case-table.rs').write_bytes(('\n'.join(rows)+'\n').encode())
