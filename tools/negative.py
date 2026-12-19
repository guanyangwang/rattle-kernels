"""Prove the tests are sensitive. Mutations live in temporary project copies."""
from pathlib import Path
import tempfile,subprocess,json,os
root=Path(__file__).resolve().parents[1]
checker=root/'upstream-rattle/rattle/build/cargo/release/antt'
cases=[
 ('life','birth-at-four','eqb n 3 ||','eqb n 4 ||'),
 ('life','xor-for-carry','let hi3 = y d f','let hi3 = x d f'),
 ('life','seam-off-by-one','(prev / 2 ^ 63)','(prev / 2 ^ 62)'),
 ('life','missed-generation','next-cells w h (generations n w h a)','generations n w h a'),
 ('life','rotate-instead-of-wrap','(before 4 l) l)','(after 4 l) l)'),
 ('rsqrt','wrong-denominator','(2 ^ 73)','(2 ^ 72)'),
 ('rsqrt','bad-decoding','raw - 1056964608','raw - 1056964609'),
]
for name,tag,old,new in cases:
    with tempfile.TemporaryDirectory(dir=root/'build') as tmp:
        dst=Path(tmp);(dst/'src').mkdir()
        manifest=json.loads((root/'proofs'/name/'antt-project.json').read_text())
        manifest['mounts']={k:str((root/'proofs'/name/v).resolve()) for k,v in manifest['mounts'].items()}
        (dst/'antt-project.json').write_text(json.dumps(manifest))
        s=(root/name/'specs/Lib.antt').read_text()
        assert old in s and old!=new
        (dst/'src/Lib.antt').write_text(s.replace(old,new,1))
        p=subprocess.run([checker,'check','--no-cache','src'],cwd=dst,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        log=root/'results'/('rejected-'+tag+'.log');log.write_text(p.stdout)
        print(tag,p.returncode,p.stdout.splitlines()[0][:145],flush=True)
        assert p.returncode==1 and '0 rejected,' not in p.stdout and 'Parse:' not in p.stdout
