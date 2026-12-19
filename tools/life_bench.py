#!/usr/bin/env python3
"""Interleaved rounds. Each input is reconstructed inside every method; time only updates."""
import argparse,csv,datetime,hashlib,pathlib,random,statistics,subprocess,os,sys
p=argparse.ArgumentParser()
p.add_argument('binary',type=pathlib.Path)
p.add_argument('output',type=pathlib.Path)
p.add_argument('--last',type=int,default=3)
p.add_argument('--rounds',type=int,default=7)
p.add_argument('--lemire', action='store_true')
p.add_argument('--packed', action='store_true')
p.add_argument('--only',type=str)
p.add_argument('--held-out',action='store_true')
p.add_argument('--fresh',action='store_true')
p.add_argument('--narrow',action='store_true')
p.add_argument('--trial',action='store_true')
a=p.parse_args()
exe=str(a.binary.resolve())
os.sched_setaffinity(0,{int(os.environ.get('BENCH_CPU','6'))})
now=lambda:datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds')
print(now(),exe,hashlib.sha256(a.binary.read_bytes()).hexdigest(),os.sched_getaffinity(0),flush=True)
subprocess.run([exe],check=True)
cases=[(1024,1024,96,50,17771)] if a.trial else [
 (256,256,1024,50,78113),(1024,1024,96,50,78113),(2048,2048,32,50,82421),
 (4096,4096,12,50,71129),(2048,2048,32,102,82421),(1024,1024,96,101,95773),
 (1024,1024,1,50,78113)]
if a.held_out:
    cases=[(w,h,t,k,seed+104729) for w,h,t,k,seed in cases]
    cases += [(1536,709,64,31,627713)]
if a.narrow:
    cases=[(256,256,1024,50,182842),(256,256,2048,50,624907),(256,256,1024,101,97531),(256,256,1024,102,99171),(256,257,1024,50,624907)]
if a.fresh:
    cases=[(w,h,t,k,s+1000003) for w,h,t,k,s in cases]
    if not a.narrow:
        cases += [(3072,2053,64,43,6039361),(4096,4096,128,50,8236129)]
rng=random.Random(20261218+int(a.fresh))
with a.output.open('w', newline='') as f:
    wr=csv.writer(f);wr.writerow('utc,round,slot,method,width,height,steps,kind,seed,ns,conversion_ns,hash'.split(','))
    for case in cases:
        wall={i:[] for i in (map(int,a.only.split(',')) if a.only else range(a.last+1))}
        if a.packed:
            if case[:2]==(256,256): wall[97]=[]
            wall[98]=[]
        if a.lemire: wall[99]=[]
        ref=None
        for r in range(-1,a.rounds):
            order=list(wall);rng.shuffle(order)
            for slot,m in enumerate(order):
                row=list(map(int,subprocess.check_output(['build/lemire' if m==99 else 'build/packed' if m in (97,98) else exe,str(m),*map(str,case)],text=True).strip().split(',')))
                if row[:6]!=[m,*case] or len(row)!=9 or row[6]<=0: raise ValueError(row)
                if ref is None: ref=row[-1]
                if row[-1]!=ref: raise ValueError((case,ref,row))
                wr.writerow([now(),r,slot,*row]); f.flush()
                if r>=0:wall[m].append(row[6])
        print(now(),case,'Gcell/s',*[f'L{k}={case[0]*case[1]*case[2]/statistics.median(v):.3f}' for k,v in wall.items()],flush=True)
