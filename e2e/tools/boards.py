"""Bytewise cross-check against a separately compiled, scalar toroidal oracle."""
import hashlib,subprocess
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
scenarios=[(50,78113,96),(101,95773,96),(102,82421,96),(103,113,7),(0,5,4),(100,7,4),(31,627713,13)]
def audit(folder,v,out):
    w={'L':256,'C':256,'X':1024}[v[0]]
    oracle=out/'bin/board'
    count=0
    dst=folder/'boards.csv'
    with dst.open('w') as f:
        f.write('width,kind,seed,t,population,fnv64\n')
        for k,s,t in scenarios:
            with subprocess.Popen([folder/'life','sweep',str(t),str(k),str(s),'1'],stdout=subprocess.PIPE) as p:
                check=subprocess.run([oracle,str(w),str(t),str(k),str(s)],stdin=p.stdout,capture_output=True,text=True)
                p.stdout.close()
                status=p.wait()
                if status or check.returncode or len(check.stdout.splitlines())!=t+1:
                    (folder/'counterexample.txt').write_text(f'{w} {t} {k} {s}\n'+check.stderr)
                    raise RuntimeError((status,check.returncode,check.stderr))
                f.write(check.stdout)
                count+=t+1
    return {'boards':count,'bytes':count*w*w,'oracle_sha256':sha(oracle),'audit_sha256':sha(dst)}
