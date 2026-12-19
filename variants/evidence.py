"""Require the original generated sources. Report target-dependent binary differences."""
import pathlib,json,sys,os
orig=json.loads(pathlib.Path('variants/reference.json').read_text())
e=pathlib.Path(os.environ['E'])
for v in sys.argv[1:]:
    rec=json.loads((e/'archive'/v/'pass.json').read_text())
    for k in ['sources','compiler','upstream']:
        if rec[k]!=orig[v][k]:raise RuntimeError(f'{v} {k} differs from published experiment')
    print(v,'same sources, compiler and revision;', 'binary identical' if rec['binary']==orig[v]['binary'] else 'binary differs, see local pass.json for this target')
