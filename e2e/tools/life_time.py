#!/usr/bin/env python3
"""Whole-call timings. Legacy timing scopes are explicit, and kept in separate columns."""
from gate import root, out, stamp, tree, sha, need, build
import argparse,csv,random,statistics,os,json,subprocess
p=argparse.ArgumentParser()
p.add_argument('name')
p.add_argument('methods',nargs='+')
p.add_argument('--seed',type=int,default=78113)
p.add_argument('--shuffle',type=int,default=23017)
p.add_argument('--rounds',type=int,default=17)
p.add_argument('--ms',type=float,default=30)
p.add_argument('--primary',action='store_true')
p.add_argument('--kind',type=int,default=50)
p.add_argument('--w',type=int,default=256)
args=p.parse_args()
cpu=int(os.environ.get('BENCH_CPU','6'))
os.sched_setaffinity(0,{cpu})
rng=random.Random(args.shuffle)
w=args.w
def resolve(v):
    if v.startswith('old'):
        prog=root/'build/release/life'
        return prog,int(v[3:]),sha(prog),'old_kernel_io'
    if v.startswith('all'):
        prog=out/'bin/packed_all'
        return prog,int(v[3:]),sha(prog),'external_whole'
    if v.startswith('ref'):
        prog=root/'build/packed'
        return prog,int(v[3:]),sha(prog),'external_kernel'
    d=out/'archive'/v
    rec=json.loads((d/'pass.json').read_text())
    directory,pkg=build(v)
    need(pkg=='life' and rec['sources']==tree(root/directory) and rec['audit']['boards']>=323,v)
    need(sha(d/pkg)==sha(d/(pkg+'.verdict'))==rec['binary'],v)
    need(v[0] in {256:'LC',1024:'X'}[w],v)
    return d/pkg,0,rec['binary'],'algorithm'
commands={v:resolve(v) for v in args.methods}
(out/'bench').mkdir(exist_ok=True)
cases=[(96,args.kind,args.seed)] if args.primary else [(96,50,args.seed),(1,50,args.seed),(95,50,args.seed),(96,101,95773),(96,102,82421)]
with (out/'bench'/(args.name+'.csv')).open('x') as file:
    wr=csv.writer(file)
    wr.writerow('utc cpu shuffle round slot id scope w t kind seed reps ns kernel_ns io_ns fnv64 binary_sha256'.split())
    for t,kind,seed in cases:
        samples={v:[] for v in commands}; common=set(); reps={}
        for i in range(-1,args.rounds):
            order=list(commands)
            rng.shuffle(order)
            for j,v in enumerate(order):
                prog,m,h,scope=commands[v]
                need(sha(prog)==h, v+' changed')
                k=reps.get(v,1)
                if scope in ('algorithm','external_whole'):
                    line=subprocess.check_output([prog,*(['bench'] if scope=='algorithm' else [str(m),str(w)]),str(t),str(kind),str(seed),str(k)],text=True)
                    a,b,c,d,e,ns,s=map(int,line.split(','))
                    need((a,b,c,d,e)==(w,t,kind,seed,k),line)
                    if i<0:reps[v]=max(1,min(8192,round(k*args.ms*1e6/ns)))
                    core=io=''
                else:
                    line=subprocess.check_output([prog,*map(str,(m,w,w,t,kind,seed))],text=True)
                    mid,a,b,c,d,e,core,io,s=map(int,line.split(','))
                    need((mid,a,b,c,d,e)==(m,w,w,t,kind,seed),line)
                    ns=core+io
                common.add(s)
                need(ns>0 and len(common)==1,(common,line,v))
                if i>=0:samples[v].append(ns/k)
                wr.writerow([stamp(),cpu,args.shuffle,i,j,v,scope,w,t,kind,seed,k,ns,core,io,s,h]);file.flush()
        print(stamp(),w,t,kind,'us',*[f'{v}={statistics.median(s)/1e3:.3f}' for v,s in samples.items()],flush=True)
