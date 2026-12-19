#!/usr/bin/env python3
"""Verify the verdict binary on a bijection of all uint32 values, stream by stream."""
import csv,json,subprocess as sp,os,argparse,hashlib
from gate import out,sha,need,stamp,root,tree,build
p=argparse.ArgumentParser()
p.add_argument("methods",nargs='+')
p.add_argument('--name',default='universe')
p.add_argument('--bits',type=int,default=32,choices=range(20,33))
p.add_argument('--chunk',type=int,default=23,choices=range(18,25))
p.add_argument('--cpu',type=int,default=2)
args=p.parse_args()
os.sched_setaffinity(0,{args.cpu})

od=out/'stress'/args.name
od.mkdir(parents=True,exist_ok=True)
limit=1<<args.bits
for v in args.methods:
    is_full=v[0] in 'FD'
    oracle=out/('bin/finite_check' if is_full else 'bin/universe')
    folder=out/'archive'/v
    exe=folder/'rsqrt'
    if v=='D00':
        exe=out/'bin/finite_avx'
        rec={'binary':sha(exe)}
    else:
        rec=json.loads((folder/'pass.json').read_text())
        d,pkg=build(v)
        need(v[0] in 'BF' and tree(root/d)==rec['sources'] and sha(exe)==rec['binary']==sha(folder/'rsqrt.verdict'),v)
    num=int(v[1:])
    # Odd coefficients are units modulo 2^32. 0 uses identity ordering.
    a=(0x9e3779b1+num*2744)%(1<<32) if num else 1
    b=(0x51c123+num*11507)%(1<<32) if num else 0
    table=od/(v+'.csv')
    start=valid=0
    if table.exists():
        with table.open() as f:
            for row in csv.DictReader(f):
                need(int(row['start'])==start and (int(row['a']),int(row['b']))==(a,b) and row['binary_sha256']==rec['binary'] and row['oracle']==sha(oracle),row)
                start+=int(row['n']);valid+=int(row['valid'])
    print(stamp(),v,'begin',start,'limit',limit,flush=True)
    with table.open('a') as file:
        wr=csv.writer(file)
        if start==0:wr.writerow('utc id start n a b tail valid fnv64 binary_sha256 oracle'.split())
        j=(start>>args.chunk)
        while start<limit:
            size=min(limit-start,(1<<args.chunk)+(j%8))
            command=list(map(str,(start,size,a,b)))
            with sp.Popen([oracle,'emit',*command],stdout=sp.PIPE) as src:
                with sp.Popen([exe,'raw'],stdin=src.stdout,stdout=sp.PIPE) as candidate:
                    src.stdout.close()
                    result=sp.run([oracle,'check',*command],stdin=candidate.stdout,text=True,capture_output=True)
                    candidate.stdout.close()
                    status=(src.wait(),candidate.wait(),result.returncode)
                    if any(status):
                        (od/(v+'.failure')).write_text(repr((status,command))+result.stderr)
                        raise RuntimeError((status,command,result.stderr))
            n,ok,h=map(int,result.stdout.split(','))
            need(n==size and sha(exe)==rec['binary'],v)
            wr.writerow([stamp(),v,start,size,a,b,n%8,ok,h,rec['binary'],sha(oracle)])
            file.flush()
            valid+=ok; start+=size; j+=1
            if j%128==0:print(stamp(),v,start,valid,flush=True)
    need(start==limit and (args.bits!=32 or valid==(0x7f7fffff if is_full else 1<<24)),(v,start,valid))
    print(stamp(),v,'OK',start,'in',valid,'out',start-valid,flush=True)
