#!/usr/bin/env python3
"""Use only gate-approved binaries. Controls get a distinct letter and label."""
import argparse,csv,random,time,statistics,os,subprocess,json
from gate import out,sha,tree,root,need,stamp
from make import build
a=argparse.ArgumentParser()
a.add_argument('name')
a.add_argument('methods',nargs='+')
a.add_argument('--n',type=int,nargs='+',default=[2048,131072,16777216])
a.add_argument('--mode',type=int,default=0,choices=range(5))
a.add_argument('--rounds',type=int,default=17)
a.add_argument('--seed',type=int,default=210129)
a.add_argument('--ms',type=float,default=35)
args=a.parse_args()
cpu=int(os.environ.get('BENCH_CPU','6'))
os.sched_setaffinity(0,{cpu})
rng=random.Random(args.seed)
def resolve(v):
    if v=='D00':
        prog=out/'bin/finite_avx'
        return prog,args.mode,sha(prog)
    if v[0]!='F':need(args.mode==0,'modes require full-domain variants')
    if v[0]=='R':
        prog=out/'bin/rsqrt_avx' if int(v[1:])>=90 else root/'build/release/rsqrt'
        if int(v[1:]) >= 111:prog=out/'bin/rsqrt_wide'
        return prog,int(v[1:]),sha(prog)
    d=out/'archive'/v
    rec=json.loads((d/'pass.json').read_text())
    folder,pkg=build(v)
    need(pkg=='rsqrt' and rec['sources']==tree(root/folder) and rec['audit']['exact']==16777216,v)
    need(sha(d/pkg)==sha(d/(pkg+'.verdict'))==rec['binary'],v)
    return d/pkg,args.mode,rec['binary']
commands={v:resolve(v) for v in args.methods}
(out/'bench').mkdir(exist_ok=True)
with (out/'bench'/(args.name+'.csv')).open('x') as file:
    w=csv.writer(file)
    w.writerow('utc cpu seed round slot id n reps ns hash binary_sha256'.split())
    for n in args.n:
        samples={v:[] for v in commands}; sums={};reps={}
        for i in range(-1,args.rounds):
            order=list(commands)
            rng.shuffle(order)
            for j,v in enumerate(order):
                prog,m,h=commands[v]
                need(sha(prog)==h,'changed '+v)
                k=reps.get(v,max(1,131072//n))
                line=subprocess.check_output([prog,str(m),str(n),str(k),'bench'],text=True)
                mid,count,rep,ns,check=map(int,line.strip().split(','))
                need([mid,count,rep]==[m,n,k] and ns>0 and sums.setdefault(v,check)==check,line)
                if i<0: reps[v]=max(1,min(65536,round(k*args.ms*1000000/ns)))
                else: samples[v].append(ns/n/k)
                w.writerow([stamp(),cpu,args.seed,i,j,v,n,k,ns,check,h]);file.flush()
        need(len({s for v,s in sums.items() if v[0] in 'SBDF'})==1,sums)
        print(stamp(),n,'ns/input',*[f'{v}={statistics.median(s):.4f}' for v,s in samples.items()],flush=True)
