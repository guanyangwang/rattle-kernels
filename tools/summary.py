"""Print selected same-run medians. Keep all timing rounds in the raw CSV files."""
from pathlib import Path
import csv, statistics, sys
from collections import defaultdict
root=Path(__file__).resolve().parents[1]/'results'
tag=sys.argv[1]
def rows(name):
    with (root/f'{name}-{tag}.csv').open() as f:
        yield from csv.DictReader(f)
print('Life: Gcell/s, then ms including conversion for L12 and L20')
for shape in [(1024,96),(4096,128)]:
    rates=defaultdict(list)
    costs=defaultdict(list)
    for r in rows('packed'):
        if int(r['round'])<0 or int(r['kind'])!=50: continue
        w,h,t,m=(int(r[k]) for k in ('width','height','steps','method'))
        if (w,t)!=shape: continue
        rates[m].append(w*h*t/int(r['ns']))
        costs[m].append((int(r['ns'])+int(r['conversion_ns']))/1e6)
    print(shape,*(f'L{m}={statistics.median(rates[m]):.2f}' for m in (12,20,98,99)),
          *(f'L{m}={statistics.median(costs[m]):.3f}ms' for m in (12,20)))
for suffix,methods in [('',[0,2,6,9,10,17,20,22,28]),('-papers',[90,92,96,97,101,102,103,108,109])]:
    audit={int(r['method']):r for r in rows('rsqrt-audit'+suffix)}
    time=defaultdict(list)
    for r in rows('rsqrt-time'+suffix):
        if int(r['round'])<0: continue
        m,n=int(r['method']),int(r['n'])
        time[m,n].append(int(r['ns'])/int(r['reps'])/n)
    print('GCC AVX2' if suffix else tag,'ns/value (2K, 128K, 16M), max relative error, rounding misses')
    for m in methods:
        r=audit[m]
        assert int(r['n'])==1<<24
        print(f'R{m:<3}',*(f'{statistics.median(time[m,n]):9.4f}' for n in [2048,131072,1<<24]),
              f"{float(r['maxerr']):11.5g}",int(r['n'])-int(r['correct']))
