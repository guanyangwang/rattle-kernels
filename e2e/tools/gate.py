#!/usr/bin/env python3
"""Only build the proved targets. Archive the executable actually emitted by verdict."""
from pathlib import Path
import datetime, hashlib, json, os, re, shutil, subprocess, sys, difflib
from make import build, root
os.chdir(root)
out=Path(os.environ.get('E',root/'build/e2e')).resolve()
os.environ['E']=str(out)
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def tree(d):return {str(f.relative_to(d)):sha(f) for f in sorted(d.rglob('*')) if f.is_file()}
def need(b,s):
    if not b: raise RuntimeError(str(s))
def stamp():return datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds')
def verify(v):
    start=stamp()
    d,pkg=build(v)
    folder=out/'archive'/v
    folder.mkdir(exist_ok=True,parents=True)
    mark=folder/'pass.json'
    if mark.exists(): mark.rename(folder/'prior.json')
    runner='e2e/tools/try.sh'
    subprocess.run([runner,v],check=True)
    log=out/'attempts'/v
    need(tree(log/'source')==tree(root/d),'sources changed during build')
    for f in ['command','bazel.log']: shutil.copyfile(log/f,folder/f)
    need(not re.search('axiom', (log/'bazel.log').read_text(),re.I),'review build assumptions')
    rec={'id':v,'utc':start, 'compiler':sha('upstream-rattle/rattle/build/rattle'),
         'upstream':subprocess.check_output(['git','-C','upstream-rattle','rev-parse','HEAD'],text=True).strip(),
         'sources':tree(root/d),'program':pkg,'command':(log/'command').read_text().splitlines()[0],
         'build_config':{str(p):sha(p) for p in ['MODULE.bazel','.bazelrc','.bazelversion','MODULE.bazel.lock']}}
    need(rec['upstream']==(root/'results/upstream.rev').read_text().strip(),'wrong upstream')
    subprocess.run(['git','-C','upstream-rattle','diff','--quiet','HEAD'],check=True)
    subprocess.run(['sha256sum','--status','-c','results/compiler.sha256'],check=True)
    b=root/'bazel-bin'/d
    files=[b/(pkg+'_core'+ext) for ext in ['.contracts','.theorem','.typing']]+[b/'run'/(pkg+ext) for ext in ['.theorem','.verdict','']]
    for x in files:
        need(x.is_file() and x.stat().st_size>0,x)
        tmp=folder/(x.name+".tmp")
        shutil.copy2(x,tmp)
        tmp.replace(folder/x.name)
    rec['proof_files']={x.name:sha(x) for x in files}
    rec['binary']=sha(folder/pkg)
    need(rec['binary']==sha(folder/(pkg+'.verdict')),'published binary differs from verdict')
    axioms=[x for x in b.rglob('*.axioms') if x.is_file()]
    rec['axiom_files']={str(p.relative_to(b)):p.read_text() for p in axioms}
    need(not any(x.strip() for x in rec['axiom_files'].values()),'nonempty assumptions')
    need(not any(re.search(r'\b(axiom|unproved|unsafe|extern|trusted|admit|sorry|proved)\b',s.read_text()) for s in (root/d).rglob('*') if s.is_file()),'unsafe options')
    neg=subprocess.run([runner,v,'build','wrong'])
    bad=out/'attempts'/(v+'wrong')
    err=(bad/'bazel.log').read_text()
    shutil.copyfile(bad/'bazel.log',folder/'negative.log')
    patch=''.join(difflib.unified_diff((log/'source/src/lib.rt').read_text().splitlines(True),(bad/'source/src/lib.rt').read_text().splitlines(True),'original','mutation'))
    (folder/'negative.diff').write_text(patch)
    need(neg.returncode and patch and 'Checking the theorem' in err and 'has goals' in err,'mutation did not fail proof')
    need(all("has goals" in line for line in err.splitlines() if line.startswith("error: ")), "additional mutation diagnosis")
    rec['rejected']=[s.strip() for s in err.splitlines() if s.startswith('    goal') and re.search(r'goal (returns|prove|loop-|.*invariant|.*-requires)',s)]
    need(rec['rejected'], 'wrong failure type')
    exe=str(folder/pkg)
    subprocess.run([exe],check=True,stdout=(folder/'self-test.txt').open('w'))
    if pkg=='rsqrt':
        audit=out/'bin/audit'
        need(audit.exists(),'build checker first')
        with subprocess.Popen([exe,'0','16777216','1','dump'],stdout=subprocess.PIPE) as stream:
            check=subprocess.check_output([audit,v],stdin=stream.stdout,text=True)
            need(stream.wait()==0,'bad stream')
        (folder/'audit.csv').write_text(check)
        fields=check.strip().split(',')
        need(fields[1]=='16777216' and fields[12:14]==['16777216','0'],check)
        rec['audit']={'oracle_sha256':sha(audit),'audit_sha256':sha(folder/'audit.csv'),'exact':int(fields[12]),'max_ulp':int(fields[13])}
    else:
        import boards
        rec['audit']=boards.audit(folder,v,out)
    need(rec['binary']==sha(exe) and rec['sources']==tree(root/d),'inputs or binary changed')
    rec['finished']=stamp()
    mark.write_text(json.dumps(rec,indent=2,ensure_ascii=False)+'\n')
    print('PASS',v,rec['binary'],rec['audit'],flush=True)
if __name__=='__main__':
    for v in sys.argv[1:]: verify(v)
