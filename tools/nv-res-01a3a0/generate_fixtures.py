#!/usr/bin/env python3
# Independent literal oracle for 01a3a0. Does not parse implementation or read real proc.
import json
import sys
from copy import deepcopy
from pathlib import Path
A='Max address space 1048576 2097152 bytes\n'
B=A
SA='Name:\tsynthetic\nVmSize:\t100 kB\n'
SB='VmSize: 200 kB\n'
MA='MemAvailable: 700 kB\nCommitLimit: 1000 kB\nCommitted_AS: 400 kB\n'
MB='MemAvailable: 650 kB\nCommitLimit: 900 kB\nCommitted_AS: 500 kB\n'
order=['limits_a','status_a','mode_a','meminfo_a','std_hint','meminfo_b','mode_b','status_b','limits_b']
base={'limits_a': A,'status_a':SA,'mode_a':'2\n','meminfo_a':MA,'std_hint':3,
      'meminfo_b':MB,'mode_b':'2\n','status_b':SB,'limits_b':B}
K=lambda n: {'fact':{'Known':n},'reason':'Measured'}
N=lambda r: {'fact':'NotApplicable','reason':r}
U=lambda r: {'fact':'Unknown','reason':r}
default={'address':K(843776),'commit':K(409600),'physical':K(665600),
         'process_group':U('UnsupportedProvider'),'disk':U('UnsupportedProvider'),
         'workers':U('UnsupportedProvider'),'std_worker_hint':{'Known':3},
         'cgroup_ancestors':0,'full_hierarchy':False}
cases=[]
def add(name, changes, outcomes):
    inp=deepcopy(base); inp.update(changes)
    exp=deepcopy(default); exp.update(outcomes)
    cases.append({'name':name,'observation_id':123,'read_sequence':order,'inputs':inp,'expected':exp})
def err(x):return {'read_error':x}
add('finite_both_samples',{}, {})
add('unlimited_mode0_skip_irrelevant_bad_fields',
 {'limits_a':'Max address space unlimited unlimited bytes\n',
  'limits_b':'Max address space unlimited unlimited bytes\n',
  'status_a':err('PermissionDenied'),'status_b':'broken VmSize\n','mode_a':'0\n','mode_b':'0\n',
  'meminfo_a':'MemAvailable: 700 kB\nCommitted_AS: bad\n',
  'meminfo_b':'MemAvailable: 650 kB\nCommitLimit: bad\n'},
 {'address':N('ExplicitUnlimited'),'commit':N('ModeNotStrict')})
add('strict_mode1_non_strict',{'mode_a':' 1\n','mode_b':'\t1\n'},
 {'commit':N('ModeNotStrict')})
add('soft_changed_precedes_invalid_status',
 {'limits_b':'Max address space 1048577 2097152 bytes\n','status_a':err('Missing')},
 {'address':U('Changed')})
add('hard_changed_soft_same_changed',
 {'limits_b':'Max address space 1048576 3145728 bytes\n'},
 {'address':U('Changed')})
add('limits_duplicate_even_malformed_one',
 {'limits_a':'Max address space bad bad bytes\n'+A,'limits_b':err('Missing')},
 {'address':U('Ambiguous')})
add('first_invalid_limits_a_file_before_b_grammar',
 {'limits_a':err('PermissionDenied'),'limits_b':'Max address space junk 1 bytes\n'},
 {'address':U('PermissionDenied')})
add('limits_relevant_bad_grammar',
 {'limits_a':'Max address space +1048576 2097152 bytes\n'},
 {'address':U('Malformed')})
add('limits_numeric_overflow_literal_not_sentinel',
 {'limits_a':'Max address space 18446744073709551616 18446744073709551616 bytes\n'},
 {'address':U('Overflow')})
add('limits_u64_max_finite',
 {'limits_a':'Max address space 18446744073709551615 unlimited bytes\n',
  'limits_b':'Max address space 18446744073709551615 unlimited bytes\n'},
 {'address':K(18446744073709346815)})
add('vmsize_duplicate_beats_malformed',
 {'status_a':'VmSize: nonsense\nVmSize: 100 kB\n','status_b':err('Missing')},
 {'address':U('Ambiguous')})
add('vmsize_wrong_unit',
 {'status_a':'VmSize: 100 KB\n'}, {'address':U('Malformed')})
add('vmsize_conversion_overflow',
 {'status_a':'VmSize: 18014398509481984 kB\n'}, {'address':U('Overflow')})
add('vmsize_at_or_above_limit_zero',
 {'status_a':'VmSize: 1024 kB\n','status_b':'VmSize: 2048 kB\n'}, {'address':K(0)})
add('vmsize_missing_key_unrelated_ignored',
 {'status_a':'VmRSS: 1 kB\nOops malformed\n'}, {'address':U('Missing')})
add('mode_changed_even_non_strict',
 {'mode_a':'0\n','mode_b':'1\n','meminfo_a':'MemAvailable: 700 kB\n'},
 {'commit':U('Changed')})
add('mode_a_malformed_before_b_missing',
 {'mode_a':'02\n','mode_b':err('Missing')}, {'commit':U('Malformed')})
add('strict_commit_limit_duplicate_over_as_invalid',
 {'meminfo_a':MA+'CommitLimit: broken\nCommitted_AS: overflow\n'},
 {'commit':U('Ambiguous')})
add('strict_commit_as_bad_a_before_limit_missing_b',
 {'meminfo_a':'MemAvailable: 700 kB\nCommitLimit: 1000 kB\nCommitted_AS: foo\n',
  'meminfo_b':'MemAvailable: 650 kB\nCommitted_AS: 500 kB\n'},
 {'commit':U('Malformed')})
add('strict_commit_above_cap_and_physical_zero',
 {'meminfo_b':'MemAvailable: 0 kB\nCommitLimit: 1 kB\nCommitted_AS: 2 kB\n'},
 {'commit':K(0),'physical':K(0)})
add('meminfo_a_permission_independent_address',
 {'meminfo_a':err('PermissionDenied')}, {'commit':U('PermissionDenied'),'physical':U('PermissionDenied')})
add('physical_missing_first_even_b_read_error',
 {'meminfo_a':'CommitLimit:1000 kB\nCommitted_AS:400 kB\n',
  'meminfo_b':err('Io')}, {'commit':U('Io'),'physical':U('Missing')})
add('physical_wrong_units_commit_independent',
 {'meminfo_a':MA.replace('700 kB','700 bytes')}, {'physical':U('Malformed')})
add('physical_duplicate_commit_independent',
 {'meminfo_b':MB+'MemAvailable: gibberish\n'}, {'physical':U('Ambiguous')})
add('physical_conversion_overflow_commit_independent',
 {'meminfo_b':MB.replace('650 kB','18014398509481984 kB')}, {'physical':U('Overflow')})
add('strict_commit_numeric_overflow',
 {'meminfo_a':MA.replace('1000 kB','18446744073709551616 kB')}, {'commit':U('Overflow')})
add('unrelated_bad_lines_ignored_complete_final_record',
 {'limits_a':'Odd irrelevant\n'+A.rstrip('\n'),
  'status_a':'Whatever:\tbad\nVmSize: 100 kB',
  'meminfo_a':'Dirty: bad\n'+MA.rstrip('\n'),
  'mode_b':'2'}, {})
add('full_payload_exact_65536_eof',
 {'meminfo_a':{'prefix':MA,'fill_char':'X','total_bytes':65536}},
 {})
add('overlong_payload_no_partial_positive',
 {'meminfo_a':{'prefix':MA,'fill_char':'X','total_bytes':65537}},
 {'commit':U('TooLarge'),'physical':U('TooLarge')})
add('worker_hint_overflow_unknown',
 {'std_hint':4294967296}, {'std_worker_hint':'Unknown'})
add('worker_hint_error_unknown',
 {'std_hint':err('Io')}, {'std_worker_hint':'Unknown'})
add('interrupted_no_retry',
 {'status_a':err('Interrupted')}, {'address':U('Io')})
add('address_limit_b_invalid_before_status_a_invalid',
 {'limits_b':err('Io'),'status_a':'VmSize: broken\n'}, {'address':U('Io')})
add('strict_mode_b_invalid_before_meminfo_a_invalid',
 {'mode_b':err('PermissionDenied'),'meminfo_a':err('Io')},
 {'commit':U('PermissionDenied'),'physical':U('Io')})
add('limits_inconsistent_soft_exceeds_hard',
 {'limits_a':'Max address space 1048576 100 bytes\n'}, {'address':U('Malformed')})
add('limits_unlimited_soft_finite_hard_inconsistent',
 {'limits_a':'Max address space unlimited 1048576 bytes\n'}, {'address':U('Malformed')})
add('leading_zero_decimals_accepted',
 {'limits_a':'Max address space 0001048576 0002097152 bytes\n',
  'status_a':'VmSize: 000100 kB\n','meminfo_a':MA.replace('700 kB','000700 kB')},
 {})
add('status_missing_colon_relevant_malformed',
 {'status_a':'VmSize 100 kB\n'}, {'address':U('Malformed')})
add('status_space_before_colon_relevant_malformed',
 {'status_a':'VmSize : 100 kB\n'}, {'address':U('Malformed')})
add('status_key_prefix_not_relevant',
 {'status_a':'VmSizeExtra: very bad\nVmSize: 100 kB\n'}, {})
add('status_malformed_key_duplicate_ambiguous',
 {'status_a':'VmSize 123 kB\nVmSize: 100 kB\n'}, {'address':U('Ambiguous')})
add('mode_cr_rejected',
 {'mode_a':'2\r\n'}, {'commit':U('Malformed')})
add('all_host_measurements_independent_unknown',
 {'limits_a':err('Missing'),'mode_a':err('Missing'),'meminfo_a':err('Missing'),'std_hint':err('Io')},
 {'address':U('Missing'),'commit':U('Missing'),'physical':U('Missing'),'std_worker_hint':'Unknown'})
out={'schema':'NV-RES-01a3a0-independent-fixtures-v1','case_count':len(cases),
 'status':'synthetic input expectations only; not actual Linux measurements',
 'read_rules':{'max_payload_bytes':65536,'max_chunk_bytes':4096,'one_sentinel_byte':True,
  'full_payload_recipe':'prefix followed by filler repeated to exact total bytes; EOF after total bytes; filler is unrelated final line',
  'read_error':'Intentional fixture provider error, Interrupted maps Io; no retry'},
 'cases':cases}
Path(sys.argv[1] if len(sys.argv)>1 else Path(__file__).with_name('fixtures.json')).write_bytes((json.dumps(out,ensure_ascii=True,indent=2)+'\n').encode('utf-8'))
print(len(cases))
