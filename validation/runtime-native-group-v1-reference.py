"""Independent integer admissions and peak/retained model for fixed 3-role group."""
import sys
MAX=(1<<64)-1
ISIZE=(1<<63)-1 # renderer uses symbolic cap for target-width-specific cases separately
def admission(lengths, ctx, job, work_ctx, work_job, slots, occupied=(0,0,0),
              old_ctx=0,old_job=0,spent_ctx=0,spent_job=0,observed=None):
    req=tuple(n*w for n,w in zip(lengths,(4,8,8)))
    agg=sum(req); w=sum(lengths)
    for i,b in enumerate(req):
        if b>ISIZE:return ('Representation','ResidentBytes',None,b,ISIZE,i)
    if agg>MAX:return ('Representation','ResidentBytes',None,agg,MAX,None)
    for dim,cap,used,needed in zip(('ReservationSlots','OwnerSlots','PinSlots'),slots,occupied,(3,2,2)):
        if used+needed>cap:return ('MetadataLimit',dim,'Metadata',used+needed,cap,None)
    for code,dim,layer,need,cap in [
        ('ResidentLimit','ResidentBytes','Context',old_ctx+agg,ctx),
        ('ResidentLimit','ResidentBytes','Job',old_job+agg,job),
        *((('HeadroomLimit','HostAdditionalBytes','Observed',observed[0]+agg+512,observed[1]),) if observed else ()),
        ('WorkLimit','WorkCredits','Context',spent_ctx+w,work_ctx),
        ('WorkLimit','WorkCredits','Job',spent_job+w,work_job)
    ]:
        if need>cap:return (code,dim,layer,need,cap,None)
    return None
def cases():
    for s in [(2,1,1),(3,1,1),(3,2,1),(0,0,0)]:
        yield ((5,3,2),100,100,100,100,s)
    yield ((5,3,2),59,59,100,100,(3,2,2))
    yield ((5,3,2),100,59,100,100,(3,2,2))
    yield ((5,3,2),100,100,9,9,(3,2,2))
    yield ((5,3,2),100,100,100,9,(3,2,2))
    yield ((0,0,0),0,0,0,0,(2,2,2))
    yield ((0,0,0),0,0,0,0,(3,1,2))
def render():
    yield '// Independent integer group admission references; canonical LF.'
    yield 'const CASES:&[AdmissionCase]=&['
    for lens,ctx,job,wc,wj,slots in cases():
        e=admission(lens,ctx,job,wc,wj,slots)
        code,dim,layer,need,cap,role=e
        assert role is None
        yield f'AdmissionCase{{lengths:GroupLengthsV1{{scratch_u32:{lens[0]},final_u64:{lens[1]},final_f64:{lens[2]}}},ctx:{ctx},job:{job},work_ctx:{wc},work_job:{wj},slots:({slots[0]},{slots[1]},{slots[2]}),code:Code::{code},dim:Dim::{dim},layer:Layer::{layer},need:{need},cap:{cap}}},'
    yield '];'
if __name__=='__main__':sys.stdout.buffer.write(('\n'.join(render())+'\n').encode('ascii'))
