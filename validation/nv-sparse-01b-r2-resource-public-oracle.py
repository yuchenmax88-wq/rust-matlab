"""Public independent sparse 01b resource+ordinary arithmetic oracle.
No E source imports. Structural L from explicit graph clique elimination, independent
of numeric gather/scatter implementation; uses binary64 operation replay with Python floats."""
import hashlib, json, math, struct, pathlib, sys
from collections import Counter
import importlib.util
def module(path,name):
    spec=importlib.util.spec_from_file_location(name,path);x=importlib.util.module_from_spec(spec);spec.loader.exec_module(x);return x
Q=module(pathlib.Path(__file__).with_name("nv-sparse-01b-r2-resource-quote.py"),"quote")
HARD=(8*1024*1024,40_000_000,16*1024*1024)
EPS=2.220446049250313e-16
def bits(x):return struct.unpack("<Q",struct.pack("<d",x))[0]
def frombits(x):return struct.unpack("<d",struct.pack("<Q",x))[0]
def u64(*xs):return struct.pack("<"+"Q"*len(xs),*xs)
def u32(xs):return b"".join(struct.pack("<I",x)for x in xs)
def raw(xs):return b"".join(struct.pack("<d",x)for x in xs)
class Refusal(Exception):
    def __init__(self,reason,need=None,cap=None,delta=None,op=None,word=None,other=None,actual=None,expected=None):
        self.fields=dict(reason=reason,need=need,cap=cap,requested_delta=delta,operation=op,raw_word=word,mirror_raw_word=other,actual=actual,expected=expected)
def plan(cols,p=None,large_diag=False):
    n=len(cols);provided=p is not None;p=list(range(n))if p is None else list(p);q=[0]*n
    for j,i in enumerate(p):q[i]=j
    ptr=[0];rows=[]
    for col in cols:rows+=col;ptr.append(len(rows))
    m=len(rows)
    if large_diag:lcols=[[i]for i in range(n)]
    else:
        g=[set(q[i]for i in cols[p[k]]if q[i]!=k)for k in range(n)];lcols=[]
        for j in range(n):
            suffix=sorted(i for i in g[j]if i>j);lcols.append([j]+suffix)
            for i in suffix:g[i].discard(j)
            for a,i in enumerate(suffix):
                for k in suffix[a+1:]:g[i].add(k);g[k].add(i)
    lptr=[0];lr=[];inc=[[]for _ in range(n)];u=0
    for j,col in enumerate(lcols):
        start=len(lr);lr+=col;lptr.append(len(lr));d=len(col)-1;u+=d*(d+1)//2
        for i,row in enumerate(col[1:],1):inc[row].append([j,start+i])
    iptr=[0];pairs=[]
    for row in inc:pairs+=row;iptr.append(len(pairs))
    f=len(lr)
    ph=hashlib.sha256(b"nv-sparse-pattern-v1\0"+u64(n,m)+u32(ptr)+u32(rows)).digest()
    lh=hashlib.sha256(b"nv-sparse-llt-symbolic-plan-v1\0"+u64(n,m,f,u)+bytes([int(provided)])+ph+u32(p)+u32(q)+u32(lptr)+u32(lr)+u32(iptr)+u32([a for pair in pairs for a in pair])).digest()
    return dict(n=n,m=m,f=f,u=u,p=p,q=q,ptr=ptr,rows=rows,lptr=lptr,lrows=lr,iptr=iptr,pairs=pairs,
        pattern_digest=ph.hex(),plan_digest=lh.hex(),provided=provided)
def dense_cols(A):
    n=len(A);cols=[];vals=[]
    for j in range(n):
        col=[]
        for i in range(n):
            if A[i][j]!=0:col.append(i);vals.append(float(A[i][j]))
        cols.append(col)
    return cols,vals
def star(n):
    cols=[list(range(n))]+[[0,j]for j in range(1,n)]
    # Strictly diagonally dominant, finite SPD; order choice drives structural fill.
    v=[float(n+1)]+[-1.]*(n-1)
    for _ in range(1,n):v += [-1.,2.]
    return cols,v
class Oracle:
    def __init__(self,pl,values,cols=None,source_extra=0,caps=HARD,cuts=True,cancel=None):
        self.pl=pl;self.n=pl["n"];self.m=pl["m"];self.f=pl["f"];self.u=pl["u"]
        self.cols=cols if cols is not None else [pl["rows"][pl["ptr"][j]:pl["ptr"][j+1]]for j in range(self.n)]
        self.ptr=[0];self.rows=[]
        for col in self.cols:self.rows+=col;self.ptr.append(len(self.rows))
        self.v=list(values);self.caps=caps;self.record_all=cuts;self.cancel=cancel
        self.S=8*(len(self.ptr)+len(self.rows)+len(self.v))+source_extra
        self.P=4*(3*self.n+3+self.m+3*self.f);self.q=Q.quote(self.n,self.m,self.f,self.u,S=self.S,P=self.P)
        self.W=0;self.since=0;self.polls=0;self.groups=Counter();self.events=Counter();self.completed=Counter()
        self.live=0;self.peak=0;self.allocs={};self.releases=0;self.phase="Entry";self.coord={};self.next_group=None
        self.scale=None;self.eps=None;self.pending=False;self.result=None;self.records=[];self.event_hash=hashlib.sha256()
    def charge(self,g,c):
        if self.W+c>self.caps[1]:raise Refusal("WORK_LIMIT",self.W+c,self.caps[1],c)
        self.W+=c;self.groups[g]+=1
    def snap(self,event):
        return dict(event=event,phase=self.phase,coords=dict(self.coord),next_group=self.next_group,work=self.W,polls=self.polls,groups=dict(self.groups),counts=dict(self.completed),live=self.live,peak=self.peak,allocs=dict(self.allocs),releases=self.releases,scale_bits=None if self.scale is None else bits(self.scale),threshold_bits=None if self.eps is None else bits(self.eps),pending=self.pending)
    def poll(self,event,entry=False):
        if not entry:self.charge("poll",1)
        self.polls+=1;self.since=0;self.events[event]+=1
        r=self.snap(event);self.event_hash.update(json.dumps(r,sort_keys=True,separators=(",",":")).encode()+b"\n")
        if self.record_all or event!="Meter" or self.polls in (1,2,128,256,512,1000):self.records.append(r)
        if self.cancel==self.polls-1:raise Refusal("CANCELLED")
    def step(self,g,c):
        self.next_group=g
        if self.since+c>256:self.poll("Meter")
        self.charge(g,c);self.since+=c
    def begin(self,phase):
        self.phase=phase;self.coord={};self.next_group=None;self.poll("Begin:"+phase)
    def at(self,**coord):self.coord=coord
    def alloc(self,name,words,width):
        self.at(allocation=name);self.next_group=None;self.poll("BeforeAlloc:"+name);self.step("alloc",64)
        b=words*width;assert self.live+b<=self.caps[0]
        self.completed["reserve_requests"]+=1;self.completed["successful_reserves"]+=1
        self.allocs[name]=b;self.live+=b;self.peak=max(self.peak,self.live)
    def release(self,name):
        self.at(allocation=name);self.step("release",64);self.live-=self.allocs.pop(name);self.releases+=1
    def digest(self,phase,header,words,encode):
        self.begin(phase);hash=hashlib.sha256();length=0;tag="source"if phase=="HashSource"else"factor"
        def feed(buf):
            nonlocal length
            b=(length+len(buf))//64-length//64
            self.step("hash_feed",len(buf)+64*b);hash.update(buf);length+=len(buf)
            self.completed[tag+"_hash_bytes"]+=len(buf);self.completed[tag+"_hash_blocks"]+=b
        for p in range(0,len(header),64):
            self.at(header_byte=p);buf=header[p:p+64];self.step("hash_header_byte_chunk",len(buf));self.completed[tag+"_hash_header_bytes"]+=len(buf);feed(buf)
        for k in range(0,len(words),8):
            part=words[k:k+8]
            if encode:
                for i,_ in enumerate(part):self.at(factor_slot=k+i);self.step("hash_encode_word",2);self.completed["factor_hash_encoded_words"]+=1
            self.at(**({"factor_slot":k}if encode else{"original_slot":k}));feed(raw(part))
        pads=(length+9+63)//64-length//64;self.at();self.step("hash_finish",64*pads);self.completed[tag+"_hash_blocks"]+=pads
        return hash.digest()
    def finite(self,v,op):
        if not math.isfinite(v):raise Refusal("ARITHMETIC_NONFINITE",op=op,word=bits(v))
        return v
    def run(self):
        p=self.pl;n=self.n;m=self.m;f=self.f;u=self.u;caps=self.caps;B,W,P=caps
        try:
            self.poll("Entry",True);self.phase="Admission"
            for cap,hard,r in zip(caps,HARD,("Resident","Work","Payload")):
                if cap>hard:self.at(resource=r);raise Refusal("CAPABILITY",cap,hard)
            self.live=self.S+self.P;self.peak=self.live
            if len(self.rows)!=m:raise Refusal("PATTERN_MISMATCH",actual=len(self.rows),expected=m)
            if self.q["B"]>B:raise Refusal("RESIDENT_LIMIT",self.q["B"],B)
            if self.q["payload"]>P:raise Refusal("PAYLOAD_LIMIT",self.q["payload"],P)
            if self.q["floor"]>W:raise Refusal("WORK_LIMIT",self.q["floor"],W,self.q["floor"])
            self.charge("open_metadata",1024);self.charge("poll",1);self.poll("Admitted")
            self.begin("RebindPointers")
            for k,v in enumerate(self.ptr):
                self.at(original_ptr=k);self.step("rebind_ptr",4);self.completed["ptr_attempted"]+=1
                if v!=p["ptr"][k]:raise Refusal("PATTERN_MISMATCH",actual=v,expected=p["ptr"][k])
                self.completed["ptr_matched"]+=1
            self.begin("RebindRows")
            for k,v in enumerate(self.rows):
                self.at(original_slot=k);self.step("rebind_row",4);self.completed["rows_attempted"]+=1
                if v!=p["rows"][k]:raise Refusal("PATTERN_MISMATCH",actual=v,expected=p["rows"][k])
                self.completed["rows_matched"]+=1
            self.begin("Raw")
            for s,v in enumerate(self.v):
                self.at(original_slot=s);self.step("raw_word",4);self.completed["raw_attempted"]+=1
                if not math.isfinite(v):raise Refusal("NONFINITE",op="source_nonfinite",word=bits(v))
                if v==0:raise Refusal("EXPLICIT_ZERO",op="source_explicit_zero",word=bits(v))
                self.completed["raw_checked"]+=1
            self.begin("OriginalSymmetry");scale=0.
            for j,col in enumerate(self.cols):
                self.at(original_col=j);self.step("original_sym_col",4)
                for s,i in enumerate(col,self.ptr[j]):
                    self.at(original_col=j,original_row=i,original_slot=s);self.step("original_entry",8);v=self.v[s];self.completed["original_entries_attempted"]+=1
                    if i==j:
                        self.completed["original_diag_attempts"]+=1
                        if v<=0:raise Refusal("DIAGONAL_NONPOSITIVE",op="original_diagonal_nonpositive",word=bits(v))
                        self.completed["original_diagonals"]+=1
                    elif i>j:
                        self.step("mirror_setup",6);lo=self.ptr[i];hi=self.ptr[i+1];match=None
                        while lo<hi:
                            self.step("mirror_compare",4);mid=lo+(hi-lo)//2;self.completed["mirror_comparisons"]+=1
                            if self.rows[mid]==j:match=mid;break
                            if self.rows[mid]<j:lo=mid+1
                            else:hi=mid
                        self.step("mirror_value_compare",6);self.completed["mirror_value_attempts"]+=1
                        assert match is not None;other=self.v[match]
                        if other!=v:raise Refusal("NOT_SYMMETRIC",op="original_pair_not_symmetric",word=bits(v),other=bits(other))
                        self.completed["mirrors_verified"]+=1
                    scale=max(scale,abs(v));self.completed["scale_words"]+=1
                self.completed["original_columns"]+=1
            self.scale=scale;self.eps=(32.*EPS)*n
            sd=self.digest("HashSource",b"nv-sparse-llt-source-f64-v1\0"+u64(n,m)+bytes.fromhex(p["pattern_digest"]),self.v,False)
            self.begin("Numeric")
            self.alloc("Values",f,8);v=[]
            for s in range(f):
                self.at(factor_slot=s);self.step("init_value",2);v.append(0.);self.completed["values_initialized"]+=1
            self.alloc("Dot",n,8);dot=[]
            for i in range(n):
                self.at(factor_row=i);self.step("init_dot",2);dot.append(0.);self.completed["dot_initialized"]+=1
            self.alloc("Mark",n,4);mark=[]
            for i in range(n):
                self.at(factor_row=i);self.step("init_mark",2);mark.append(None);self.completed["mark_initialized"]+=1
            for j in range(n):
                self.at(factor_col=j);self.step("factor_col",4);self.completed["factor_columns_started"]+=1
                lo,hi=p["lptr"][j:j+2]
                for s in range(lo,hi):
                    i=p["lrows"][s];self.at(factor_col=j,factor_row=i,target_slot=s);self.step("slot_prepare",8);mark[i]=s;dot[i]=0.;self.completed["slots_prepared"]+=1
                def target(i):
                    s=mark[i];assert s is not None and lo<=s<hi and p["lrows"][s]==i
                    return s
                oldj=p["p"][j]
                for s,oldi in enumerate(self.cols[oldj],self.ptr[oldj]):
                    i=p["q"][oldi];self.at(factor_col=j,factor_row=i,original_col=oldj,original_row=oldi,original_slot=s);self.step("source_map",5);self.completed["source_maps"]+=1
                    if i<j:continue
                    self.step("normalize_scatter",12);t=target(i);assert bits(v[t])==0
                    self.coord["target_slot"]=t;self.completed["normalization_attempts"]+=1;z=self.v[s]/scale
                    self.finite(z,"normalize_nonfinite")
                    if z==0 and self.v[s]!=0:raise Refusal("NORMALIZATION_ERASURE",op="normalize_erasure",word=bits(z))
                    v[t]=z;self.completed["normalizations"]+=1;self.completed["scatter_writes"]+=1
                for k,s in p["pairs"][p["iptr"][j]:p["iptr"][j+1]]:
                    self.at(factor_col=j,prior_col=k,prior_slot=s);self.step("incident_entry",8);assert k<j and p["lrows"][s]==j
                    cache=v[s];self.completed["incident_entries"]+=1
                    for t in range(s,p["lptr"][k+1]):
                        i=p["lrows"][t];self.at(factor_col=j,factor_row=i,prior_col=k,prior_slot=t);self.step("update",12)
                        self.coord["target_slot"]=target(i);self.completed["product_attempts"]+=1;z=self.finite(v[t]*cache,"dot_product");self.completed["products"]+=1
                        self.completed["add_attempts"]+=1;z=self.finite(dot[i]+z,"dot_add");self.completed["adds"]+=1
                        dot[i]=z;self.completed["updates"]+=1
                cache=None
                for s in range(lo,hi):
                    i=p["lrows"][s];self.at(factor_col=j,factor_row=i,target_slot=s);self.step("final_cell",8)
                    old=v[s];self.completed["subtract_attempts"]+=1;d=self.finite(old-dot[i],"cell_subtract");self.completed["subtractions"]+=1
                    if i==j:
                        self.step("diag_guard_sqrt",12);self.completed["diagonal_attempts"]+=1
                        if d<=0:raise Refusal("NOT_SPD",op="schur_diag_nonpositive",word=bits(d))
                        denom=max(abs(old),dot[i]);assert denom>0 and math.isfinite(denom)
                        self.completed["ratio_attempts"]+=1;r=self.finite(d/denom,"diag_ratio");self.completed["ratios"]+=1
                        if r<=self.eps:raise Refusal("NEAR_PIVOT",op="diag_ratio_le_threshold",word=bits(r))
                        self.completed["sqrt_attempts"]+=1;d=self.finite(math.sqrt(d),"diag_sqrt");assert d>0;self.completed["sqrts"]+=1;cache=d
                        v[s]=d;self.completed["pivots"]+=1
                    else:
                        self.step("offdiag_divide",6);self.completed["divide_attempts"]+=1;assert cache is not None
                        d=self.finite(d/cache,"offdiag_divide");v[s]=d;self.completed["divides"]+=1
                    self.completed["final_writes"]+=1
                self.completed["factor_columns_completed"]+=1
            assert self.completed["updates"]==u and self.completed["final_writes"]==f
            self.release("Dot");self.release("Mark")
            fd=self.digest("HashFactor",b"nv-sparse-llt-factor-ord-v1\0"+u64(n,m,f,u)+bytes.fromhex(p["plan_digest"])+sd+u64(bits(self.scale),bits(self.eps)),v,True)
            self.phase="BeforePublish";self.at();self.next_group=None;self.poll("BeforePublish");self.charge("final_metadata",1024);self.pending=True;self.phase="Commit";self.poll("Commit")
            self.result=dict(source_digest=sd.hex(),factor_digest=fd.hex(),scale_bits=bits(scale),threshold_bits=bits(self.eps),retained=self.q["retained"])
            if n<=32:self.result["values_bits"]=[bits(x)for x in v]
            assert self.live==self.q["retained"]and self.peak==self.q["B"]
            assert self.q["floor"]<=self.W<=self.q["upper"]
            outcome="SUCCESS"
        except Refusal as e:outcome=dict(**e.fields,phase=self.phase,coords=self.coord,next_group=self.next_group)
        return dict(n=n,m=m,f=f,u=u,quote=self.q,caps=self.caps,outcome=outcome,result=self.result,work=self.W,polls=self.polls,groups=dict(self.groups),counts=dict(self.completed),events=dict(self.events),peak=self.peak,live_before_return=self.live,scale_bits=None if self.scale is None else bits(self.scale),threshold_bits=None if self.eps is None else bits(self.eps),pending_before_return=self.pending,event_digest=self.event_hash.hexdigest(),cuts=self.records)
def fixture_data():
    out={};fixtures=[]
    for label,A,p in [("scalar-minsub",[[frombits(1)]],None),("scalar-provided",[[1.]], [0]),
        ("ordinary-product-underflow",[[1.,frombits(1)],[frombits(1),1.]],None),
        ("chain-perm",[[4.,1.,0.],[1.,5.,-1.],[0.,-1.,6.]],[2,0,1]),
        ("triangle-cancel-positive-zero",[[1.,1.,1.],[1.,4.,1.],[1.,1.,4.]],None),
        ("disconnected",[[4.,0.,1.],[0.,9.,0.],[1.,0.,4.]],None),
        ("indefinite",[[1.,2.],[2.,1.]],None),
        ("negative-diagonal",[[-1.,0.],[0.,2.]],None),
        ("asymmetric",[[4.,1.],[2.,4.]],None),
        ("asym-normalization-collapse",[[2.**1023,math.nextafter(1.,2.)],[1.,2.**1023]],None),
        ("threshold-equal",[[1.,1.-2.**-47],[1.-2.**-47,1.]],None),
        ("threshold-above",[[1.,math.nextafter(1.-2.**-47,0.)],[math.nextafter(1.-2.**-47,0.),1.]],None),
        ("threshold-below",[[1.,math.nextafter(1.-2.**-47,1.)],[math.nextafter(1.-2.**-47,1.),1.]],None),
        ("product-overflow",[[frombits(1),1.],[1.,1.]],None),
        ("sum-overflow",[[math.nextafter(2.**-1023,0.),0.,1.],[0.,math.nextafter(2.**-1023,0.),1.],[1.,1.,1.]],None),
        ("local-erasure",[[1.,frombits(1)],[frombits(1),2.]],None),
        ("singular-before-later-erasure",[[4.,4.,0.],[4.,4.,0.],[0.,0.,frombits(1)]],None)]:
        c,v=dense_cols(A);fixtures.append((label,plan(c,p),v,c,0,HARD))
    # Genuine legacy Raw controls use pre-existing positive-diagonal symbolic plan;
    # actual source legacy buffers supplied later by isolated native constructor.
    c,v=dense_cols([[4.,1.],[1.,4.]])
    for name,w in [("legacy-positive-zero",0.),("legacy-negative-zero",-0.),("raw-inf",float("inf")),("raw-nan",float("nan"))]:
        val=v.copy();val[1]=w;fixtures.append((name,plan(c),val,c,0,HARD))
    # Same n/M, relocated symmetric edge and exact pointers/rows mismatch.
    c,v=dense_cols([[4.,1.,0.],[1.,4.,0.],[0.,0.,4.]])
    c2,v2=dense_cols([[4.,0.,1.],[0.,4.,0.],[1.,0.,4.]])
    fixtures.append(("same-m-relocated",plan(c),v2,c2,0,HARD))
    c,v=dense_cols([[4.,1.,0.,0.],[1.,4.,0.,0.],[0.,0.,4.,1.],[0.,0.,1.,4.]])
    c2,v2=dense_cols([[4.,0.,1.,0.],[0.,4.,0.,1.],[1.,0.,4.,0.],[0.,1.,0.,4.]])
    fixtures.append(("same-ptr-relocated-rows",plan(c),v2,c2,0,HARD))
    # Legal spare-capacity source geometry in private scoped fixture; exact symbolic plan never owns source.
    fixtures.append(("spare-source",plan(c,[2,0,3,1]),v,c,96,HARD))
    for name,p,v,c,se,cap in fixtures:
        o=Oracle(p,v,c,se,cap).run();o["input"]=dict(plan_ptr=p["ptr"],plan_rows=p["rows"],plan_order=p["p"]if p["provided"]else None,plan_pattern_digest=p["pattern_digest"],plan_digest=p["plan_digest"],source_cols=c,source_bits=[bits(x)for x in v],source_extra=se);out[name]=o
        for i,e in enumerate(o["cuts"]):
            z=Oracle(p,v,c,se,cap,cancel=i).run();assert z["outcome"]["reason"]=="CANCELLED" and z["cuts"][-1]==e and z["result"] is None
    for label in ["scalar-minsub","chain-perm"]:
        name,p,v,c,se,_=next(x for x in fixtures if x[0]==label);o=out[name];q=o["quote"];b,w,pay=q["B"],o["work"],q["payload"]
        for tag,cap in [("exact",(b,w,pay)),("resident-1",(b-1,w,pay)),("payload-1",(b,w,pay-1)),("work-1",(b,w-1,pay)),("floor-1",(b,q["floor"]-1,pay)),("hard-all",(HARD[0]+1,HARD[1]+1,HARD[2]+1)),("all-zero",(0,0,0))]:
            out[label+"-"+tag]=Oracle(p,v,c,se,cap).run();out[label+"-"+tag]["input"]=out[label]["input"]
    c,v=star(512)
    out["star-center-512"]=Oracle(plan(c),v,c,cuts=False).run()
    out["star-leaf-512"]=Oracle(plan(c,list(range(1,512))+[0]),v,c,cuts=False).run()
    # Center-first n267: success floor fits40M but conservative upper exceeds it.
    # Must quote valid, actual dynamic meter (not quote upper) owns final admission.
    c,v=star(267);out["star-center-267-upper-over-hard"]=Oracle(plan(c),v,c,cuts=False).run()
    return out
if __name__=="__main__":
    out=fixture_data();pathlib.Path(sys.argv[1]).write_text(json.dumps(out,sort_keys=True,separators=(",",":"),allow_nan=False)+"\n")
    for k,v in out.items():print(k,v["outcome"],v["work"],v["polls"],v["peak"],v["quote"]["floor"],v["quote"]["upper"])
