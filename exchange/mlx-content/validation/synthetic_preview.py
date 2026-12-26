"""Independent synthetic ZIP32/MLX text-only envelope. No claim of MATLAB provenance."""
import json, pathlib, struct, zlib, hashlib, subprocess, sys
P=pathlib.Path(sys.argv[1]).resolve(strict=True); O=pathlib.Path(sys.argv[2]).resolve();O.mkdir()
T='[Content_Types].xml'; R='_rels/.rels'; D='matlab/document.xml'
I=['matlab/output.xml','metadata/coreProperties.xml','metadata/mwcoreProperties.xml','metadata/mwcorePropertiesExtension.xml','metadata/mwcorePropertiesReleaseInfo.xml']
roles=[T,R,D,*I]
dec='<?xml version="1.0" encoding="UTF-8"?>'
types=dec+'<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'+''.join(f'<Default ContentType="{v}" Extension="{k}"/>' for k,v in [
('rels','application/vnd.openxmlformats-package.relationships+xml'),('xml','application/vnd.mathworks.matlab.code.document+xml')])+''.join(f'<Override ContentType="{v}" PartName="/{k}"/>' for k,v in zip(I,['text/xml','application/vnd.openxmlformats-package.core-properties+xml','application/vnd.mathworks.package.coreProperties+xml','application/vnd.mathworks.package.corePropertiesExtension+xml','application/vnd.mathworks.package.corePropertiesReleaseInfo+xml']))+'</Types>'
rels=dec+'<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'+''.join(f'<Relationship Id="rId{i+1}" Target="{k}" Type="{v}"/>' for i,(k,v) in enumerate(zip([D,I[0],I[2],I[3],I[4],I[1]],['http://schemas.mathworks.com/matlab/code/2013/relationships/document','http://schemas.mathworks.com/matlab/code/2013/relationships/output','http://schemas.mathworks.com/package/2012/relationships/coreProperties','http://schemas.mathworks.com/package/2014/relationships/corePropertiesExtension','http://schemas.mathworks.com/package/2019/relationships/corePropertiesReleaseInfo','http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties'])))+'</Relationships>'
head=dec+'<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:pPr><w:pStyle w:val="code"/></w:pPr><w:r><w:t><![CDATA['
tail=']]></w:t></w:r></w:p></w:body></w:document>'
code='a = 2;\n% 字符、引号 "quote" 和制表\t\nwrite_text("RUAT_SHOULD_NOT_EXECUTE", "sample");\n'
base={T:types.encode(), R:rels.encode(),D:(head+code+tail).encode(),**{i:b'IGNORE THIS OPAQUE PAYLOAD' for i in I}}
def wire(records, bad_crc=None, bad_member=None, suffix=None, bad_marker=None):
    out=bytearray(); c=bytearray(); offsets={}
    for name,data in records:
        raw=name.encode(); off=len(out)
        deflater=zlib.compressobj(6,zlib.DEFLATED,-15); packed=deflater.compress(data)+deflater.flush()
        assert zlib.decompress(packed,-15)==data
        if suffix==name: packed+=b'\x00'
        crc=zlib.crc32(data)
        if name==bad_crc:crc^=1
        extra=b'' if name==T else b'\x01\x00\x10\x00'+b'\x00'*16
        if name==bad_marker:extra=extra[:-1]+b'\x01'
        if name==bad_member:packed=bytes([packed[0]^0xff])+packed[1:]
        out+=struct.pack('<I5H3I2H',0x04034b50,20 if name==T else 45,0,8,0,0,crc,len(packed),len(data),len(raw),len(extra))+raw+extra+packed
        c+=struct.pack('<I6H3I5H2I',0x02014b50,0,20,0,8,0,0,crc,len(packed),len(data),len(raw),0,0,0,1,0,off)+raw
    n=len(records)
    return bytes(out+c+struct.pack('<I4H2IH',0x06054b50,0,0,n,n,len(c),len(out),0))
def change(name,value):
    r=base.copy();r[name]=value;return list(r.items())
cases={
 'valid':(wire(list(base.items())),True),
 'ignored_corrupt':(wire(list(base.items()),bad_member=I[0]),True),
 'bad_doc_crc':(wire(list(base.items()),bad_crc=D),False),
 'bad_doc_stream':(wire(list(base.items()),bad_member=D),False),
 'trailing_deflate':(wire(list(base.items()),suffix=D),False),
 'bad_marker':(wire(list(base.items()),bad_marker=D),False),
 'external_rel':(wire(change(R,rels.replace('Target="matlab/document.xml"','Target="https://example.invalid/doc" TargetMode="External"').encode())),False),
 'missing_rel':(wire(change(R,rels.replace('rId6','rId1').encode())),False),
 'wrong_type':(wire(change(T,types.replace('application/vnd.mathworks.matlab.code.document+xml','text/xml').encode())),False),
 'markup':(wire(change(D,(head+code+']]><w:t><![CDATA[extra'+tail).encode())),False),
 'bidi':(wire(change(D,(head+code+'\u202e'+tail).encode())),False),
 'empty_code':(wire(change(D,(head+tail).encode())),False),
 'over_code_limit':(wire(change(D,(head+''.join(chr(0x3400+i) for i in range(1500))+tail).encode())),False),
 'duplicate_name':(wire(list(base.items())+[(D,b'duplicate')]),False),
 'new_member':(wire(list(base.items())+[("extra.xml",b'unexpected')]),False),
 'missing_member':(wire([x for x in base.items() if x[0]!=I[-1]]),False),
 'path_traversal':(wire([(n if n!=I[0] else '../output.xml',v) for n,v in base.items()]),False),
 'truncated':(wire(list(base.items()))[:-1],False),
}
results=[]
for name,(data,ok) in cases.items():
    f=O/(name+'.mlx');f.write_bytes(data);before=hashlib.sha256(data).hexdigest()
    proc=subprocess.run([str(P),'preview',str(f)],cwd=O,capture_output=True,timeout=8)
    assert hashlib.sha256(f.read_bytes()).hexdigest()==before
    result={'case':name,'sha256':before,'expected_text':ok,'exit':proc.returncode,'stdout':proc.stdout.decode(),'stderr':proc.stderr.decode()}
    results.append(result)
    if ok:
        assert proc.returncode==0 and not proc.stderr, result
        r=json.loads(proc.stdout)
        assert r['schema']=='ruat-mlx-text/1' and r['status']=='text-only' and r['source_execution'] is False and r['stored_results_decoded'] is False
        assert r['code']==code and r['code_span']==[len(head.encode()),len((head+code).encode())] and r['ignored_members']==I
    else:
        assert proc.returncode==2 and not proc.stdout and proc.stderr, result
    assert not (O/'RUAT_SHOULD_NOT_EXECUTE').exists()
(O/'report.json').write_text(json.dumps({'binary':hashlib.sha256(P.read_bytes()).hexdigest(),'results':results},ensure_ascii=False,indent=2))
print(f'{len(results)} cases: {sum(i["expected_text"] for i in results)} text only, {sum(not i["expected_text"] for i in results)} rejected; no payload execution')
