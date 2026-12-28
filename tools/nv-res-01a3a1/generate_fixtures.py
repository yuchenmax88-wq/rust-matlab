"""Literal fixture oracle, frozen before production. Synthetic paths only."""
import json, sys
from pathlib import Path
# Baseline full rooted path /mock/cg, membership /outer/leaf. Fake device 0:42.
# All numeric metadata entries get deterministic unique inode by path; fs paths regular file unless marked dir.
def base():
    a={}
    def put(p,txt=None,kind='file',dev='0:42'):
        a[p]=dict(kind=kind,dev=dev,ino=len(a)+100)
        if txt is not None:a[p]['data']=txt
    put('/',kind='dir',dev='8:1');put('/mock',kind='dir',dev='8:1')
    put('/mock/cg',kind='dir')
    put('/mock/cg/cgroup.procs') # metadata only; reads forbidden
    put('/mock/cg/cgroup.controllers','memory cpu io\n')
    put('/mock/cg/cgroup.subtree_control','cpu memory\n')
    for p,enabled,cap,use,q in [('outer','memory cpu\n','100','80','550 100'),('outer/leaf','','1000','950','100 100')]:
        s='/mock/cg/'+p
        put(s,kind='dir');put(s+'/cgroup.type','domain\n')
        put(s+'/cgroup.controllers','cpu memory\n');put(s+'/cgroup.subtree_control',enabled)
        put(s+'/memory.max',cap+'\n');put(s+'/memory.current',use+'\n');put(s+'/cpu.max',q+'\n')
    return dict(nodes=a,membership='0::/outer/leaf\n',thread_membership='0::/outer/leaf\n',
        mountinfo='1 9 8:1 / / rw - ext4 /dev/mock rw\n2 1 0:42 / /mock/cg rw - cgroup2 cgroup rw\n',
        thread_status='Cpus_allowed_list:\t0-5,8,10\n',hint=6)
def K(x):return ['Known',x]
def N(x):return ['NotApplicable',x]
def U(x):return ['Unknown',x]
# Read-only source fixture operations: target phase A/B/both, dotted top-level attribute or exact node path.
fixtures=[]
def add(name,mods,group=K(20),workers=K(1),full=True,anc=3,hint=K(6)):
    fixtures.append(dict(name=name,mods=mods,expected=dict(group=group,workers=workers,full=full,ancestors=anc,hint=hint)))
def m(path,val,phase='both',attr='data'):return [phase,path,attr,val]
def t(key,val,phase='both'):return [phase,key,None,val]
def common(name,mods,reason):add(name,mods,U(reason),U(reason),False,0,hint=None) # hint conditional diagnostic, not authoritative; exact when pre-hint fail, otherwise sampled.
O='/mock/cg/outer';L=O+'/leaf';R='/mock/cg'
add('finite_same_ancestor',[])
add('leaf_more_limiting',[m(L+'/memory.current','999\n')],K(1))
add('outer_current_B',[m(O+'/memory.current','99\n','B')],K(1))
add('leaf_current_B',[m(L+'/memory.current','1010\n','B')],K(0))
add('zero_cap',[m(O+'/memory.max','0')],K(0))
add('zero_current',[m(O+'/memory.current','0'),m(L+'/memory.current','0')],K(100))
add('leaf_max',[m(L+'/memory.max','max')],K(20))
add('outer_max',[m(O+'/memory.max','max')],K(50))
add('both_max',[m(O+'/memory.max','max'),m(L+'/memory.max','max')],N('ExplicitUnlimited'))
add('numeric_max_finite',[m(O+'/memory.max','18446744073709551615'),m(O+'/memory.current','18446744073709551614'),m(L+'/memory.max','max')],K(1))
add('limit_changed',[m(O+'/memory.max','101','B')],U('Changed'))
add('max_tag_changed',[m(O+'/memory.max','max','B')],U('Changed'))
add('malformed_memory',[m(O+'/memory.max','+1')],U('Malformed'))
add('memory_overflow',[m(O+'/memory.max','18446744073709551616')],U('Overflow'))
add('memory_malformed_before_overflow',[m(O+'/memory.max','18446744073709551616 x')],U('Malformed'))
add('memory_current_missing',[m(O+'/memory.current',None,attr='delete')],U('Missing'))
add('memory_current_permission',[m(O+'/memory.current','PermissionDenied',attr='read_error')],U('PermissionDenied'))
add('memory_current_io',[m(O+'/memory.current','Io',attr='read_error')],U('Io'))
add('memory_earlier_failure_wins',[m(O+'/memory.max','oops'),m(L+'/memory.current','PermissionDenied',attr='read_error')],U('Malformed'))
# Independent CPU result: baseline min(8 affinity, 6 hint, floor(550/100)=5, floor(100/100)=1).
add('cpu_parent_tighter',[m(O+'/cpu.max','250 100'),m(L+'/cpu.max','max 100')],workers=K(2))
add('cpu_fractional_floor1',[m(O+'/cpu.max','1 100'),m(L+'/cpu.max','max 100')],workers=K(1))
add('cpu_max_all',[m(O+'/cpu.max','max 100'),m(L+'/cpu.max','max 100')],workers=K(6))
add('cpu_hint_B_min',[m(O+'/cpu.max','max 100'),m(L+'/cpu.max','max 100'),t('hint',3,'B')],workers=K(3),hint=K(3))
add('cpu_affinity_min',[m(O+'/cpu.max','max 100'),m(L+'/cpu.max','max 100'),t('thread_status','Cpus_allowed_list: 0-1\n')],workers=K(2))
add('cpu_period_change',[m(L+'/cpu.max','200 200','B')],workers=U('Changed'))
add('cpu_max_period_change',[m(O+'/cpu.max','max 100'),m(O+'/cpu.max','max 200','B')],workers=U('Changed'))
add('cpu_quota_zero',[m(O+'/cpu.max','0 100')],workers=U('Malformed'))
add('cpu_period_zero',[m(O+'/cpu.max','max 0')],workers=U('Malformed'))
add('cpu_quota_overflow',[m(O+'/cpu.max','18446744073709551616 1')],workers=U('Overflow'))
add('cpu_missing',[m(O+'/cpu.max',None,attr='delete')],workers=U('Missing'))
add('cpu_permission',[m(O+'/cpu.max','PermissionDenied',attr='read_error')],workers=U('PermissionDenied'))
add('cpu_huge_valid',[m(O+'/cpu.max','18446744073709551615 1'),m(L+'/cpu.max','max 1')],workers=K(6))
add('hint_unavailable',[t('hint','UnsupportedProvider','B')],workers=U('UnsupportedProvider'),hint=U('UnsupportedProvider'))
for name,token,reason in [('overlap','0-3,3-4','Malformed'),('descending','4-2','Malformed'),('duplicate','2,2','Malformed'),('empty','','Malformed'),('trailing','1,','Malformed'),('space','1, 2','Malformed'),('overflow','4294967296','Overflow'),('total_overflow','0-4294967295','Overflow')]:
    add('affinity_'+name,[t('thread_status','Cpus_allowed_list: '+token+'\n')],workers=U(reason))
add('affinity_adjacent',[m(O+'/cpu.max','max 100'),m(L+'/cpu.max','max 100'),t('thread_status','Cpus_allowed_list: 0-1,2,3-3\n')],workers=K(4))
add('affinity_raw_change',[t('thread_status','Cpus_allowed_list: 1-6,8,10\n','B')],workers=U('Changed'))
add('affinity_duplicate_key',[t('thread_status','Cpus_allowed_list: 1\nCpus_allowed_list : 2\n')],workers=U('Ambiguous'))
# Off memory, keeping CPU valid. Child availability and parent enabled align.
off=[m(O+'/cgroup.subtree_control','cpu'),m(L+'/cgroup.controllers','cpu'),m(L+'/memory.max',None,attr='delete'),m(L+'/memory.current',None,attr='delete')]
add('memory_child_off_parent_finite',off,K(20))
add('memory_child_off_unexpected_file',off[:-1],U('Changed'))
add('memory_controller_flag_mismatch',[m(L+'/cgroup.controllers','cpu')],U('Changed'))
add('memory_controller_order_irrelevant',[m(O+'/cgroup.controllers','memory cpu','B')])
# root-only: all nonroot nodes remain irrelevant, must not read them.
rootonly=[t('membership','0::/\n'),t('thread_membership','0::/\n'),m(R+'/cgroup.subtree_control','')]
add('root_only',rootonly,N('ControllerInactive'),K(6),True,1)
# Common structural failures.
common('root_nonroot_interface_exists',[m(R+'/memory.max',dict(kind='file',dev='0:42',ino=999,data='max'),attr='add')],'IncompleteHierarchy')
common('root_procs_permission',[m(R+'/cgroup.procs','PermissionDenied',attr='meta_error')],'PermissionDenied')
common('root_controls_invalid',[m(R+'/cgroup.controllers','memory memory')],'Ambiguous')
common('child_controls_invalid',[m(O+'/cgroup.controllers','cpu @')],'Malformed')
common('directory_symlink',[m(O,'symlink',attr='kind')],'IncompleteHierarchy')
common('directory_device_wrong',[m(O,'0:43',attr='dev')],'IncompleteHierarchy')
common('directory_inode_changed',[m(O,999,phase='B',attr='ino')],'Changed')
common('prefix_inode_changed',[m('/mock',999,phase='B',attr='ino')],'Changed')
common('thread_mismatch',[t('thread_membership','0::/outer\n')],'Changed')
common('membership_changed',[t('membership','0::/outer\n','B'),t('thread_membership','0::/outer\n','B')],'Changed')
for value,reason,name in [('domain threaded','UnsupportedHierarchy','domain_threaded'),('threaded','UnsupportedHierarchy','threaded'),('domain invalid','UnsupportedHierarchy','invalid'),('unknown','Malformed','unknown')]:
    common('type_'+name,[m(O+'/cgroup.type',value)],reason)
common('legacy',[t('membership','2:memory:/outer/leaf\n0::/outer/leaf\n')],'UnsupportedHierarchy')
common('duplicate_membership',[t('membership','0::/outer/leaf\n0::/outer/leaf\n')],'Ambiguous')
common('membership_projection',[t('membership','0::/../outer\n')],'IncompleteHierarchy')
common('membership_double_slash',[t('membership','0::/outer//leaf\n')],'Malformed')
common('membership_trailing_slash',[t('membership','0::/outer/leaf/\n')],'Malformed')
common('membership_nul',[t('membership','0::/outer/leaf\u0000\n')],'Malformed')
B=base()['mountinfo']
common('no_cgroup_mount',[t('mountinfo',B.splitlines()[0]+'\n')],'IncompleteHierarchy')
common('delegated_root',[t('mountinfo',B.replace('0:42 / /mock/cg','0:42 /outer /mock/cg'))],'IncompleteHierarchy')
common('two_full_root_mounts',[t('mountinfo',B+'3 1 0:42 / /cg2 rw - cgroup2 cgroup rw\n')],'Ambiguous')
common('duplicate_mount_id',[t('mountinfo',B+'2 1 8:1 / /else rw - ext4 fake rw\n')],'Ambiguous')
common('mount_id_overflow',[t('mountinfo',B.replace('2 1 0:42','18446744073709551616 1 0:42'))],'Overflow')
common('mount_device_overflow',[t('mountinfo',B.replace('0:42','0:4294967296'))],'Overflow')
common('mount_repeated_space',[t('mountinfo',B.replace('2 1','2  1'))],'Malformed')
common('mount_unknown_escape',[t('mountinfo',B.replace('/mock/cg','/mock/cg\\777'))],'Malformed')
common('mount_file_overmount',[t('mountinfo',B+'3 2 8:1 / /mock/cg/outer/cpu.max rw - ext4 fake rw\n')],'IncompleteHierarchy')
common('mount_unvisited_descendant',[t('mountinfo',B+'3 2 8:1 / /mock/cg/other rw - ext4 fake rw\n')],'IncompleteHierarchy')
common('mount_stacked_prefix',[t('mountinfo',B+'3 1 8:1 / /mock rw - ext4 fake rw\n4 1 8:1 / /mock rw - ext4 fake rw\n')],'IncompleteHierarchy')
common('mount_raw_change',[t('mountinfo',B+'3 1 8:1 / /else rw - ext4 fake rw\n','B')],'Changed')
add('mount_component_boundary',[t('mountinfo',B+'3 1 8:1 / /mock/cgish rw - ext4 fake rw\n')])
# Rename mock mountpoint including kernel escapes. Transform all exact descendants and retain synthetic parent.
for name,raw,dec in [('space','cg\\040x','cg x'),('tab','cg\\011x','cg\tx'),('lf','cg\\012x','cg\nx'),('backslash','cg\\134x','cg\\x')]:
    add('mount_escape_'+name,[t('mountinfo',B.replace('/mock/cg','/mock/'+raw)),['both',R,'rename_prefix','/mock/'+dec]])
# Unicode byte fixture is explicit byte-preserving via Latin-1 mapping, no lossy conversion.
add('mount_non_utf8',[t('mountinfo',B.replace('/mock/cg','/mock/cgÿ')),['both',R,'rename_prefix','/mock/cgÿ']])
out=dict(schema='nv-res-01a3a1-independent-prereg-v1',encoding='Raw strings encoded latin1; phase A/B fixture maps; NotFound default for absent exact paths; no actual paths.',baseline=base(),fixtures=fixtures)
Path(sys.argv[1]).write_bytes((json.dumps(out,indent=2,ensure_ascii=True)+'\n').encode('ascii'))
print(len(fixtures))
