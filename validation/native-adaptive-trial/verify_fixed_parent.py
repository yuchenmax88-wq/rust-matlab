"""R-frozen actual parent raw digests; independent local R compared every byte."""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
CAP = ['--resident-bytes', '134217728', '--work-credits', '1000000000',
       '--payload-bytes', '33554432', '--metadata-bytes', '1000000',
       '--owner-slots', '96', '--pin-slots', '128', '--reservation-slots', '48',
       '--input-bytes', '65536', '--response-bytes', '1048576']
p = argparse.ArgumentParser()
p.add_argument('cli', type=Path)
p.add_argument('--source', required=True, type=Path)
a = p.parse_args()
base = json.loads((ROOT / 'fixed-parent-digests.json').read_text())
for k, c in base.items():
    args = [str(a.source.resolve() / v) if v.startswith('validation/') else v
            for v in c['args']]
    proc = subprocess.run([str(a.cli.resolve())] + args + CAP, capture_output=True)
    assert proc.returncode == c['status'], k
    assert len(proc.stdout) == c['bytes'], k
    assert hashlib.sha256(proc.stdout).hexdigest() == c['sha256'], k
    assert hashlib.sha256(proc.stderr).hexdigest() == c['stderr_sha256'], k
print(json.dumps({'fixed_wire_actual_digest_exact': len(base)}))
