"""Materialize one independent Bazel package per experiment or mutation."""
import pathlib as P, sys, subprocess, re, shutil
root=P.Path(__file__).resolve().parents[2]
def write(target, text):
    target.parent.mkdir(parents=True,exist_ok=True)
    if not target.is_file() or target.read_text()!=text: target.write_text(text)
def build(v,mutation=''):
    assert re.fullmatch('[SLXBFC][0-9][0-9]',v) and re.fullmatch('[a-z0-9]*',mutation)
    subject={'S':'rs','B':'batch','F':'finite','L':'life','C':'life','X':'large'}[v[0]]
    pkg='rsqrt' if subject in ('rs','batch','finite') else 'life'
    d=root/'e2e'/subject
    subprocess.run(['sha256sum','--status','-c',str(d/'pin.sha256')],check=True,cwd=root)
    name=v+mutation
    out=root/'e2e/gen'/name
    def read(f,alt=''):
        path=d/v/f
        return path.read_text() if path.exists() else (d/f).read_text() if (d/f).is_file() else alt
    def base(f): return (d/f).read_text()
    src=read('Common.rt')+read('Extra.rt')+base('Header.rt')+read('Body.rt')
    if subject in ("batch","finite"):src+=read("BatchExtra.rt")+base("BatchHeader.rt")+read("BatchBody.rt")
    if mutation:
        import json
        changes=json.loads((d/v/'mutate.json').read_text())[mutation]
        for a,b in changes:
            assert src.count(a)==1,a
            src=src.replace(a,b)
    specs=read('Imports.antt')+base('Spec.antt')+'\n'+read('Extra.antt')
    proofs=read('Proof.antt')
    inv=read('Invariants.antt')
    contents={
        'BUILD.bazel': f'load("@rattle//bazel:rules.bzl", "rattle_library")\n\nrattle_library(name = "{pkg}_core")\n',
        'src/lib.rt':src,'specs/Lib.antt':specs,'proofs/Lib.antt':proofs,
        'run/BUILD.bazel':f'''load("@rattle//bazel:rules.bzl", "rattle_binary")
rattle_binary(
    name = "{pkg}",
    deps = ["//e2e/gen/{name}:{pkg}_core", "@rattle//library/std"],
    o3 = True,
    whole_program = True,
)
''',
        'run/src/main.rs':base('main.rs'),'run/src/bench.rs':base('bench.rs'),
    }
    if inv: contents['proofs/Invariants.antt']=inv
    for path in (d/v).glob('proofs/*.antt'): contents['proofs/'+path.name]=path.read_text()
    if out.is_dir():
        for f in out.rglob('*'):
            if f.is_file() and str(f.relative_to(out)) not in contents: f.unlink()
    for k,s in contents.items():
        if re.search(r'\b(axiom|axioms|unproved|unsafe|extern|trusted|admit|sorry|proved)\b',s):
            raise ValueError('Review '+k+' for proof bypass')
        write(out/k,s)
    return str(out.relative_to(root)),pkg
if __name__=='__main__':print(*build(*sys.argv[1:]))
