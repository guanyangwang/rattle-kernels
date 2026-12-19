#!/usr/bin/env python3
"""Bit-exact full-domain audit, followed by fixed-affinity shuffled timing rounds."""
import argparse,csv,datetime,hashlib,os,pathlib,random,statistics,subprocess,sys
p=argparse.ArgumentParser()
p.add_argument('binary', type=pathlib.Path)
p.add_argument('label')
p.add_argument('--rounds',type=int,default=9)
p.add_argument('--audit-only',action='store_true')
p.add_argument('--only',type=str)
args=p.parse_args()
exe=str(args.binary.resolve())
out=pathlib.Path('results')
out.mkdir(exist_ok=True)
os.sched_setaffinity(0,{int(os.environ.get('BENCH_CPU','6'))})
now=lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds')
print(now(),exe,hashlib.sha256(args.binary.read_bytes()).hexdigest(),os.sched_getaffinity(0),flush=True)
subprocess.run([exe],check=True)
def app(m):return 'build/rsqrt_avx' if m>=90 else exe
methods=list(map(int,args.only.split(','))) if args.only else [*range(29),*range(90,99)]
fields='method,n,hash,min_p,max_p,min_x,min_y,max_x,max_y,lo,hi,maxerr,correct,maxulp,ulp_x,e2,e3,e5,e7,e24'.split(',')
audit={}
misses=out/f'rsqrt-misses-{args.label}.csv'
misses.write_text('method,x,observed,nearest,ulp\n')
with (out/f'rsqrt-audit-{args.label}.csv').open('w',newline='') as f:
    w=csv.writer(f); w.writerow(fields)
    for m in methods:
        with subprocess.Popen([app(m),str(m),'16777216','1','dump'],stdout=subprocess.PIPE) as raw:
            line=subprocess.check_output(['build/audit',str(m),str(misses)],stdin=raw.stdout,text=True).strip()
            if raw.wait()!=0:raise RuntimeError(m)
        row=line.split(',')
        assert len(row)==len(fields) and int(row[1])==2**24
        a=dict(zip(fields,row)); audit[m]=a
        if m in [10,11,12,13,15,16,24,25,26,27,28]:assert int(a['correct'])==2**24 and a['e24']=='1'
        w.writerow(row);f.flush()
        print('audit',m,a['maxerr'],a['correct'],a['maxulp'],flush=True)
if args.audit_only:sys.exit(0)
rng=random.Random(712071)
with (out/f'rsqrt-time-{args.label}.csv').open('w',newline='') as f:
    w=csv.writer(f); w.writerow(['utc','round','slot','method','n','reps','ns','hash'])
    for size in [2048,131072,1<<24]:
        times={m:[] for m in methods}; hashes={}; reps={}
        for r in range(-1,args.rounds):
            order=methods[:];rng.shuffle(order)
            for pos,m in enumerate(order):
                k=reps.get(m,max(1,(65536 if m in [10,11,12,13,15,16,24,25,26,27,28] else 1048576)//size))
                line=subprocess.check_output([app(m),str(m),str(size),str(k),'bench'],text=True).strip()
                mm,nn,kk,ns,h=map(int,line.split(','))
                assert (mm,nn,kk)==(m,size,k) and ns>0 and hashes.setdefault(m,h)==h
                w.writerow([now(),r,pos,m,size,k,ns,h]); f.flush()
                if r==-1: reps[m]=max(1,min(65536,round(k*12000000/ns)))
                else: times[m].append(ns/(nn*kk))
        print(now(),size,'ns/value',*[f'R{m}={statistics.median(ts):.4f}' for m,ts in times.items()],flush=True)
