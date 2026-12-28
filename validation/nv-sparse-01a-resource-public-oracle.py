"""Independent resource oracle, exact R1 contract only. No product code imports.
Generates public synthetic expected ledger, event/cut prefixes, original/factor/row-incidence
arrays and digests. Explicit clique oracle independently checks small pattern results.
"""
import hashlib, json, struct, pathlib
from collections import Counter
MIB=1024*1024
HARD=(8*MIB,40_000_000,16*MIB,300_000)
DOMAINP=b"nv-sparse-pattern-v1\0"; DOMAINL=b"nv-sparse-llt-symbolic-plan-v1\0"
def u64(*xs):return struct.pack("<"+"Q"*len(xs),*xs)
def u32(xs):return b"".join(struct.pack("<I",x)for x in xs)
class Refusal(Exception):
    def __init__(self,reason,need=None,cap=None,delta=None):
        self.reason,self.need,self.cap,self.delta=reason,need,cap,delta
def graph_cols(n,edges):
    cols=[{j}for j in range(n)]
    for i,j in edges:cols[i].add(j);cols[j].add(i)
    return [sorted(x)for x in cols]
def clique(cols,p):
    n=len(cols);q=[0]*n
    for i,j in enumerate(p):q[j]=i
    g=[set(q[i]for i in cols[p[k]] if q[i]!=k)for k in range(n)]
    result=[]
    for j in range(n):
        neighbors=sorted(i for i in g[j]if i>j);result.append([j]+neighbors)
        for i in neighbors:g[i].discard(j)
        for a,i in enumerate(neighbors):
            for k in neighbors[a+1:]:g[i].add(k);g[k].add(i)
    return result
class Oracle:
    def __init__(self,cols,p=None,qcap=None,source_extra=0,caps=HARD,cuts=True,cancel=None,clique_check=True):
        self.cols=cols;self.n=len(cols);self.m=sum(map(len,cols));self.provided=p is not None
        self.order=list(range(self.n))if p is None else p
        self.qcap=(len(p)if qcap is None else qcap) if p is not None else 0
        self.S=8*(self.n+1+2*self.m)+source_extra;self.Q=4*self.qcap
        self.caps=caps;self.record_all=cuts;self.cancel=cancel;self.clique_check=clique_check
        self.W=0;self.since=0;self.polls=0;self.groups=Counter();self.events=Counter()
        self.live=0;self.peak=0;self.allocs={};self.releases=0
        self.phase="Entry";self.coord=None;self.next_group=None
        self.fill_lower_bound=0;self.counted_fill=0;self.U=None;self.unique_count=0;self.unique_emit=0
        self.completed=Counter();self.records=[];self.event_digest=hashlib.sha256()
        self.pending=False;self.result=None;self.last=None
    def charge(self,name,c):
        if self.W+c>self.caps[1]:raise Refusal("WORK_LIMIT",self.W+c,self.caps[1],c)
        self.W+=c;self.groups[name]+=1
    def snapshot(self,event):
        return dict(event=event,phase=self.phase,coord=self.coord,next_group=self.next_group,
            work=self.W,polls=self.polls,groups=dict(self.groups),completed=dict(self.completed),
            current_live=self.live,peak=self.peak,allocs=dict(self.allocs),releases=self.releases,
            fill_lower_bound=self.fill_lower_bound,counted_fill=self.counted_fill,unique_count=self.unique_count,unique_emit=self.unique_emit,U=self.U,pending=self.pending)
    def poll(self,event,entry=False):
        if not entry:self.charge("poll",1)
        self.polls+=1;self.since=0;self.events[event]+=1
        r=self.snapshot(event);self.last=r
        self.event_digest.update(json.dumps(r,sort_keys=True,separators=(",",":")).encode()+b"\n")
        if self.record_all or event!="Meter" or self.polls in (1,2,128,256,512,1000):self.records.append(r)
        if self.cancel==self.polls-1:raise Refusal("CANCELLED")
    def step(self,g,c):
        self.next_group=g
        if self.since+c>256:self.poll("Meter")
        self.charge(g,c);self.since+=c
    def begin(self,phase):
        self.phase=phase;self.coord=None;self.next_group=None;self.poll("Begin:"+phase)
    def at(self,*coords):self.coord=list(coords)
    def alloc(self,name,elements,width=4):
        self.coord=[name];self.next_group=None;self.poll("BeforeAlloc:"+name)
        self.step("alloc",64);b=elements*width
        if self.live+b>self.caps[0]:raise Refusal("RESIDENT_LIMIT",self.live+b,self.caps[0])
        self.allocs[name]=b;self.live+=b;self.peak=max(self.peak,self.live)
        self.completed["reserve_requests"]+=1
    def release(self,name):
        self.coord=[name];self.step("drop",64);self.live-=self.allocs.pop(name);self.releases+=1
    def repeat(self,g,c,n,complete=None):
        for i in range(n):
            self.at(i);self.step(g,c)
            if complete:self.completed[complete]+=1
    def phases_capacity(self,F):
        n=self.n;m=self.m;P=4*(3*n+3+m+3*F)
        return (self.S+self.Q+20*n,self.S+self.Q+28*n+8+4*m+4*F,self.S+self.Q+P+4*n,P)
    def digest(self,phase,header,arrays):
        self.begin(phase);h=hashlib.sha256();total=0
        def feed(buf):
            nonlocal total
            b=(total+len(buf))//64-total//64
            self.step("hash_feed",len(buf)+64*b);h.update(buf);total+=len(buf)
            self.completed["hash_feed_bytes"]+=len(buf);self.completed["hash_blocks"]+=b
        for k in range(0,len(header),64):
            self.at("header",k);buf=header[k:k+64];self.step("hash_header_byte_chunk",len(buf));self.completed["hash_header_bytes"]+=len(buf);feed(buf)
        for label,a in arrays:
            for k in range(0,len(a),16):
                part=a[k:k+16]
                for i,_ in enumerate(part):self.at(label,k+i);self.step("hash_encode_word",2)
                self.at(label,k);feed(u32(part))
        blocks=(total+9+63)//64-total//64;self.at("finish");self.step("hash_finish",64*blocks)
        self.completed["hash_blocks"]+=blocks
        return h.hexdigest(),total,(total+9+63)//64
    def run(self):
        n=self.n;m=self.m;B,W,P,Fcap=self.caps;cols=self.cols
        try:
            self.poll("Entry",True);self.phase="Admission"
            for cap,hard,kind in zip(self.caps,HARD,("Resident","Work","Payload","Fill")):
                if cap>hard:self.at(kind);raise Refusal("CAPABILITY",cap,hard)
            if len(self.order)!=n:raise Refusal("PERMUTATION")
            self.live=self.S+self.Q;self.peak=self.live;self.fill_lower_bound=n
            if n>Fcap:raise Refusal("FILL_LIMIT",n,Fcap)
            r1=self.live+20*n
            if r1>B:raise Refusal("RESIDENT_LIMIT",r1,B)
            if r1+4096>P:raise Refusal("PAYLOAD_LIMIT",r1+4096,P)
            if W<1025:raise Refusal("WORK_LIMIT",1025,W,1025)
            self.charge("open_metadata",1024);self.charge("poll",1);self.poll("Admitted")
            self.begin("Pointers");self.repeat("ptr_pair",4,n,"ptr_pairs")
            self.begin("Rows")
            for j,rows in enumerate(cols):
                self.at(j);self.step("source_row_col",2)
                for k,i in enumerate(rows):self.at(j,i,k);self.step("source_row",4);self.completed["source_rows"]+=1
            self.begin("Raw");self.repeat("raw_word",4,m,"raw_words")
            self.begin("Symmetry")
            for j,rows in enumerate(cols):
                self.at(j);self.step("sym_col",4);diag=False
                for i in rows:
                    self.at(j,i);self.step("sym_entry",4)
                    if i==j:diag=True;continue
                    self.step("mirror_setup",6);r=cols[i];lo=0;hi=len(r);found=False
                    while lo<hi:
                        self.step("mirror_compare",4);mid=lo+(hi-lo)//2
                        if r[mid]==j:found=True;break
                        if r[mid]<j:lo=mid+1
                        else:hi=mid
                    self.step("mirror_finish",2)
                    if not found:raise Refusal("PATTERN_ASYMMETRY")
                    self.completed["mirrors"]+=1
                self.at(j);self.step("diag_finish",2)
                if not diag:raise Refusal("MISSING_DIAGONAL")
                self.completed["diagonal_columns"]+=1
            self.begin("Permutation");self.alloc("p",n);self.alloc("q",n);self.repeat("init_word",2,n)
            p=[];q=[-1]*n
            for j,v in enumerate(self.order):
                self.at(j);self.step("perm",6)
                if not 0<=v<n or q[v]!=-1:raise Refusal("PERMUTATION")
                p.append(v);q[v]=j;self.completed["perm_words"]+=1
            self.repeat("perm_verify",4,n,"perm_verified")
            self.begin("Tree");self.alloc("parent",n);self.alloc("ancestor",n);self.repeat("init_word",2,n);self.repeat("init_word",2,n)
            parent=[None]*n;anc=[None]*n
            for k,j in enumerate(p):
                self.at(k);self.step("tree_col",4)
                for old in cols[j]:
                    i=q[old];self.at(k,i);self.step("tree_map",5)
                    if i>=k:continue
                    while True:
                        self.at(k,i);self.step("tree_path_check",2)
                        if i is None or i>=k:break
                        self.step("tree_path_step",8);nx=anc[i];anc[i]=k
                        if nx is None:parent[i]=k
                        else:assert i<nx<=k
                        i=nx;self.completed["tree_steps"]+=1
            self.repeat("tree_verify",4,n,"parent_verified");self.release("ancestor")
            self.begin("Count");self.alloc("mark",n);self.alloc("count",n);self.repeat("init_word",2,n);self.repeat("init_word",2,n)
            count=[1]*n;mark=[-1]*n;self.counted_fill=n
            def reach(emit=None):
                label="reach_count" if emit is None else "reach_emit"
                for k,j in enumerate(p):
                    self.at(k);self.step(label+"_col",4)
                    for old in cols[j]:
                        i=q[old];self.at(k,i);self.step(label+"_map",5)
                        if i>=k:continue
                        while True:
                            self.at(k,i);self.step(label+"_check",2)
                            if i==k or mark[i]==k:break
                            self.step(label+"_step",8);assert parent[i]is not None and i<parent[i]<=k
                            self.step(label+"_unique",6)
                            if emit is None:
                                if self.counted_fill+1>Fcap:raise Refusal("FILL_LIMIT",self.counted_fill+1,Fcap)
                                self.counted_fill+=1;count[i]+=1;self.unique_count+=1
                            else:emit(i,k);self.unique_emit+=1
                            mark[i]=k;i=parent[i]
            reach()
            self.repeat("count_sum_u",8,n);F=self.counted_fill;self.U=sum(c*(c-1)//2 for c in count);assert F==sum(count)
            self.phase="FillAdmission";self.coord=None;self.next_group=None;self.poll("BeforeFillAdmission");self.step("fill_admission",64)
            R1,R2,R3,plan=self.phases_capacity(F);peak=max(R1,R2,R3)
            if peak>B:raise Refusal("RESIDENT_LIMIT",peak,B)
            if peak+4096>P:raise Refusal("PAYLOAD_LIMIT",peak+4096,P)
            bp=37+4*(n+1+m);bl=96+4*(2*n+2+3*F);blocks=(bp+9+63)//64+(bl+9+63)//64
            floor=6*64+4+8*n+2*F+2*n+6*n+4*(n+1+m)+4*n+5*m+4*n+3*64+4*n+4*F+2*n+4*n+6*(F-n)+8*n+4*(F-n)+4*n+4*n+8*(F-n)+4*n+8*(F-n)+bp+bl+64*blocks+133+2*(3*n+3+m+3*F)+1024
            if self.W+floor>W:raise Refusal("WORK_LIMIT",self.W+floor,W,floor)
            self.next_group=None;self.poll("AfterFillAdmission")
            self.begin("Emit");self.alloc("source_ptr",n+1);self.alloc("source_rows",m);self.alloc("lptr",n+1);self.alloc("lrows",F)
            lptr=[0];self.step("prefix_initial",2)
            for i,c in enumerate(count):self.at(i);self.step("l_prefix",8);lptr.append(lptr[-1]+c)
            self.repeat("init_word",2,F);lrow=[-1]*F;self.repeat("init_word",2,n);mark=[-1]*n
            for j in range(n):self.at(j);self.step("cursor_diag",6);count[j]=lptr[j]+1;lrow[lptr[j]]=j
            optr=[0];orow=[]
            for rows in cols:orow+=rows;optr.append(len(orow))
            self.repeat("copy_word",4,n+1,"source_ptr_copied");self.repeat("copy_word",4,m,"source_rows_copied")
            def emit(i,k):
                assert count[i]<lptr[i+1];lrow[count[i]]=k;count[i]+=1
            reach(emit)
            self.repeat("cursor_check",4,n);assert count==lptr[1:];self.release("parent");self.release("mark")
            self.begin("LVerify")
            for j in range(n):
                self.at(j);self.step("l_col_verify",4)
                for s in range(lptr[j],lptr[j+1]):self.at(j,s);self.step("l_row_verify",4);self.completed["l_rows_verified"]+=1
            actual=[lrow[lptr[j]:lptr[j+1]]for j in range(n)]
            if self.clique_check:assert actual==clique(cols,p)
            self.begin("Incidence");self.repeat("init_word",2,n);count=[0]*n
            for j in range(n):
                self.at(j);self.step("inc_count_col",4)
                for s in range(lptr[j]+1,lptr[j+1]):self.at(j,s);self.step("inc_count_slot",6);count[lrow[s]]+=1;self.completed["incidence_counts_completed"]+=1
            self.alloc("incptr",n+1);self.step("prefix_initial",2);iptr=[0]
            for i,c in enumerate(count):self.at(i);self.step("inc_prefix",8);iptr.append(iptr[-1]+c)
            self.alloc("incpairs",F-n,8);self.repeat("init_pair",4,F-n);pairs=[None]*(F-n);self.repeat("inc_cursor_reset",4,n);count=iptr[:-1].copy()
            for j in range(n):
                self.at(j);self.step("inc_emit_col",4)
                for s in range(lptr[j]+1,lptr[j+1]):
                    self.at(j,s);self.step("inc_emit_slot",8);i=lrow[s];pairs[count[i]]=(j,s);count[i]+=1;self.completed["incidence_writes_completed"]+=1
            for i in range(n):
                self.at(i);self.step("inc_row_verify",4);assert count[i]==iptr[i+1]
                for slot in range(iptr[i],iptr[i+1]):
                    self.at(i,slot);self.step("inc_pair_verify",8);j,s=pairs[slot];assert lrow[s]==i and lptr[j]<s<lptr[j+1];self.completed["incidence_pairs_verified"]+=1
            self.release("count");pairs_flat=[x for pair in pairs for x in pair]
            ph,bp,hp=self.digest("HashPattern",DOMAINP+u64(n,m),[("source_ptr",optr),("source_rows",orow)])
            lh,bl,hl=self.digest("HashPlan",DOMAINL+u64(n,m,F,self.U)+bytes([int(self.provided)])+bytes.fromhex(ph),[("p",p),("q",q),("lptr",lptr),("lrow",lrow),("incptr",iptr),("incpairs",pairs_flat)])
            self.phase="BeforePublish";self.coord=None;self.next_group=None;self.poll("BeforePublish");self.charge("final_metadata",1024);self.pending=True;self.phase="Commit";self.poll("Commit")
            self.result=dict(F=F,U=self.U,phase_capacity=[R1,R2,R3],plan_bytes=plan,pattern_digest=ph,plan_digest=lh,pattern_hash=[bp,hp],plan_hash=[bl,hl])
            if n<=16:self.result.update(p=p,q=q,source_ptr=optr,source_rows=orow,Lptr=lptr,Lrow=lrow,incptr=iptr,incpairs=pairs)
            assert self.peak==peak and self.live==self.S+self.Q+plan and self.unique_emit==self.unique_count==F-n
            outcome="SUCCESS"
        except Refusal as e:
            outcome=dict(reason=e.reason,need=e.need,cap=e.cap,requested_delta=e.delta,phase=self.phase,coord=self.coord,next_group=self.next_group)
        return dict(n=n,M=m,S=self.S,Q=self.Q,provided=self.provided,caps=self.caps,outcome=outcome,result=self.result,
            work=self.W,polls=self.polls,groups=dict(self.groups),completed=dict(self.completed),event_kinds=dict(self.events),
            peak=self.peak,current_live_before_return=self.live,fill_lower_bound=self.fill_lower_bound,counted_fill=self.counted_fill,unique_count=self.unique_count,unique_emit=self.unique_emit,
            U=self.U,pending_before_return=self.pending,event_digest=self.event_digest.hexdigest(),cuts=self.records)
def fixture_data():
    fixtures=[
      ("scalar",graph_cols(1,[]),None,None,0,HARD),
      ("scalar-provided-spare",graph_cols(1,[]),[0],7,0,HARD),
      ("chain-perm",graph_cols(3,[(0,1),(1,2)]),[2,0,1],6,0,HARD),
      ("cycle-natural",graph_cols(4,[(0,1),(1,2),(2,3),(3,0)]),None,None,0,HARD),
      ("cycle-perm-spare-owner",graph_cols(4,[(0,1),(1,2),(2,3),(3,0)]),[2,0,3,1],8,96,HARD),
      ("disconnected",graph_cols(4,[(0,2)]),None,None,0,HARD),
      ("triangle",graph_cols(3,[(0,1),(1,2),(0,2)]),None,None,0,HARD),
      ("invalid-mirror-wins-diag",[[1],[1]],None,None,0,HARD),
      ("invalid-earlier-diag",[[1],[0,1],[1,2]],None,None,0,HARD),
      ("invalid-perm-duplicate",graph_cols(3,[(0,1)]),[2,2,0],3,0,HARD),
      ("invalid-perm-range",graph_cols(3,[(0,1)]),[2,3,0],3,0,HARD),
      ("invalid-perm-length",graph_cols(3,[(0,1)]),[2,0],2,0,HARD),
      ("hard-cap-wins-perm-length",graph_cols(3,[(0,1)]),[2,0],2,0,(HARD[0]+1,HARD[1]+1,HARD[2]+1,HARD[3]+1)),
      ("minfill-before-work",graph_cols(3,[]),None,None,0,(HARD[0],0,HARD[2],2)),
      ("entry-work-short",graph_cols(1,[]),None,None,0,(HARD[0],1024,HARD[2],HARD[3])),
    ]
    out={}
    for label,c,p,pc,se,cap in fixtures:
        o=Oracle(c,p,pc,se,cap).run();out[label]=o
        if o["outcome"]=="SUCCESS":
            for i,expected in enumerate(o["cuts"]):
                failed=Oracle(c,p,pc,se,cap,cancel=i).run()
                assert failed["outcome"]["reason"]=="CANCELLED" and failed["cuts"][-1]==expected and failed["result"] is None
    # Exact successful caps and one-shorts across resident, payload, W, and min fill.
    for label in ("scalar","cycle-natural"):
        c,p,pc,se=next((c,p,pc,se)for name,c,p,pc,se,_ in fixtures if name==label)
        o=out[label];F=o["result"]["F"];peak=o["peak"];W=o["work"];R1=o["result"]["phase_capacity"][0]
        controls=[
          ("exact",(peak,W,peak+4096,F)),
          ("peak-1",(peak-1,W,peak+4096,F)),
          ("payload-1",(peak,W,peak+4095,F)),
          ("work-1",(peak,W-1,peak+4096,F)),
          ("R1-1",(R1-1,W,peak+4096,F)),
          ("initial-payload-1",(peak,W,R1+4095,F)),
          ("all-zero",(0,0,0,0)),
        ]
        for name,cap in controls:out[label+"-"+name]=Oracle(c,p,pc,se,cap).run()
    # Full actual-resource predictions on star prefix. Explicit graph oracle omitted because fill refuses before emit.
    for n,fc,w in [(800,300000,40000000),(800,300000,4961803),(512,100000,40000000),(512,100000,50000),(32,527,40000000),(32,527,14935)]:
        c=graph_cols(n,[(0,i)for i in range(1,n)])
        out[f"star-{n}-{fc}-{w}"]=Oracle(c,caps=(HARD[0],w,HARD[2],fc),cuts=False,clique_check=False).run()
    return out
if __name__=="__main__":
    path=pathlib.Path(__import__("sys").argv[1]);out=fixture_data();path.write_text(json.dumps(out,sort_keys=True,separators=(",",":"))+"\n")
    for key,v in out.items():print(key,v["outcome"],v["work"],v["polls"],v["peak"],v["counted_fill"])
