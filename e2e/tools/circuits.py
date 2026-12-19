#!/usr/bin/env python3
"""Synthesize Boolean row mergers and emit both Rattle and AnTT input files.
The templates are untrusted. The independent frozen Life spec is never edited.
XOR, AND, OR, and A & ~B are written x, a, o, ! in the expression log.
"""
import itertools as it,os,json,csv,argparse,collections,sys
from pathlib import Path
from make import root
D=root/'e2e/life'
O=Path(os.environ.get('E',root/'build/e2e'))/'search'
OPS={'x':('^','bit_xor'),'a':('&','bit_and'),'o':('|','bit_or')}
def key(x):
    a,b,c=map(sum,(x[:3],x[3:6],x[6:]))
    l=(a&1)+(b&1)+(c&1)
    h=(a>>1)+(b>>1)+(c>>1)
    return l&1,l>>1,h&1,h>>1,x[4]
def rule(x):return int(sum(x)==3 or sum(x)==4 and x[4])
def col(t):return sum(y<<i for i,y in enumerate(t))
def expr(op,a,b):return (op,a,b)
def describe(t):
    if type(t)==str:return t
    return '('+describe(t[1])+t[0]+describe(t[2])+')'
def synth():
    table={}
    for x in it.product(range(2),repeat=9):
        if table.setdefault(key(x),rule(x))!=rule(x):raise ValueError(x)
    goal=col(table.values())
    cost=[{col(c):n for n,c in zip('LKHJE',zip(*table))}]
    seen=dict(cost[0])
    # One representative per truth vector, leftmost and rightmost
    # subtrees chosen by the deterministic enumeration order.
    for n in range(1,6):
        layer={}
        for i in range((n+1)//2):
            j=n-1-i
            for a,ta in cost[i].items():
                for b,tb in cost[j].items():
                    if i==j and a>=b:continue
                    for name,m in zip('xao!~',(a^b,a&b,a|b,a&~b,b&~a)):
                        if m not in seen:
                            term=expr('!',tb,ta) if name=='~' else expr(name,ta,tb)
                            layer[m]=term
                            seen[m]=term
        cost.append(layer)
    counts=[len(t) for t in cost]
    print('Input classes',len(table),'states by cost',counts,flush=True)
    if goal in seen:raise ValueError('unexpected shorter expression')
    # Join pairs of cached expressions at one final gate. Limit to
    # a maximum of 7 gates and the five-gate table on either side.
    solutions=[]
    for n in [6,7]:
        for i in range(n-6,(n+1)//2):
            j=n-i-1
            sa,sb=cost[i],cost[j]
            for name in 'xao!~':
                def admissible(z,first):
                    if name=='x':return True
                    if name=='o':return (z|goal)==goal
                    if (first and name=='~') or (not first and name=='!'):return (z&goal)==0
                    return (z&goal)==goal
                left=[a for a in sa if admissible(a,True)]
                right=[b for b in sb if admissible(b,False)] if name!='x' else []
                for a in left:
                    if name=='x':right=[a^goal] if a^goal in sb else []
                    for b in right:
                        if i==j and name in 'xao' and a>b:continue
                        val=(a^b if name=='x' else a&b if name=='a' else a|b if name=='o' else a&~b if name=='!' else b&~a)
                        if val==goal:
                            term=expr('!',sb[b],sa[a]) if name=='~' else expr(name,sa[a],sb[b])
                            if term not in solutions:solutions.append(term)
    print('Expressions at the restricted join',len(solutions))
    return counts,solutions

def adder(bits,kind):
    i=kind%3
    a,b,c=bits[i:]+bits[:i]
    ab=('x',a,b)
    z=('x',ab,c)
    if kind<3:carry=('o',('a',a,b),('a',ab,c))
    else:carry=('x',('a',a,b),('a',ab,c))
    return z,carry

def network(form,l,h):
    s,t=adder(['a.0','b.0','c.0'],l)
    u,v=adder(['a.2','b.2','c.2'],h)
    inputs=dict(L=s,K=t,H=u,J=v,E='b.1')
    ops=[]
    cache={}
    def build(e):
        if type(e)==str:
            return build(inputs[e]) if e in inputs else e
        if e in cache:return cache[e]
        op,x,y=e
        if op=='!':return build(('x',x,('a',x,y)))
        a,b=build(x),build(y)
        name='g'+str(len(ops))
        cache[e]=name
        ops.append((name,op,a,b))
        return name
    build(form)
    return ops

def evaluate(ops):
    failed=0
    first=None
    for board in it.product([0,1],repeat=9):
        g={'b.1':board[4]}
        for i,r in enumerate('abc'):
            n=sum(board[i*3:i*3+3])
            g[r+'.0']=n&1;g[r+'.2']=n>>1
        for name,op,a,b in ops:
            g[name]={'a':g[a]&g[b],'o':g[a]|g[b],'x':g[a]^g[b]}[op]
        if g[ops[-1][0]]!=rule(board):
            failed+=1
            if first is None:first=''.join(map(str,board))
    return failed,first

def price(ops):
    times={r+'.'+i:(0 if r!='c' else 2 if i=='0' else 3) for r in 'abc' for i in '012'}
    for name,op,a,b in ops:times[name]=1+max(times[a],times[b])
    return len(ops),times[ops[-1][0]]

def emit(tag,ops):
    d=D/tag
    d.mkdir(exist_ok=True)
    for f in ['Body.rt','Common.rt','Imports.antt','Invariants.antt','mutate.json']:
        if not (d/f).exists():(d/f).symlink_to('../L13/'+f)
    def template(f):return (D/'L13'/f).read_text()
    def replace(s,left,right,block):
        i=s.index(left);j=s.index(right,i)
        return s[:i]+block+s[j:]
    def boolname(s):
        if '.' not in s:return s
        return dict(a='t',b='m',c='bot')[s[0]]+'.'+'021'[int(s[2])]
    def natname(s):
        if '.' not in s:return s
        return dict(a='t',b='m',c='b')[s[0]]+s[1:]
    rt=bo=na=pf=''
    fields={}
    def obj(x):
        if x in fields:return fields[x]+'.result',fields[x]+'.range-length'
        return 'known.args.'+x,'known.ranges.'+x[0]+'-field-'+x[2]+'-length'
    for i,(name,op,x,y) in enumerate(ops):
        token,nat=OPS[op]
        last=i==len(ops)-1
        r=x+' '+token+' '+y
        b,c=boolname(x),boolname(y)
        q={'x':f'not (beq {b} {c})','a':b+' && '+c,'o':b+' || '+c}[op]
        t=nat+' '+natname(x)+' '+natname(y)
        prefix='    '+('' if last else 'let '+name+' = ')
        rt+=prefix+r+('\n' if last else ';\n')
        bo+=prefix+q+('\n' if last else ' in\n')
        na+=prefix+t+('\n' if last else ' in\n')
        px,lx=obj(x);py,ly=obj(y)
        field='known.'+nat.replace('_','')+('' if last else '-'+name)
        fields[name]=field
        pf+=f'    let z{i} = zip {nat} {px} {py} {field}.result k {lx} {ly} small {field}.ensures.value in\n'
    code=replace(template('Extra.rt'),'    let sides =','\n}',rt.rstrip())
    spec=replace(template('Extra.antt'),'    let sides = not (beq m.0','\nabbrev reuse-test',bo)
    spec=replace(spec,'    let sides = bit_xor m.0','\npub merge-law',na)
    pf+='    let a = known.args.a in\n    let b = known.args.b in\n    let c = known.args.c in\n'
    pf+=f'    let exact : lane {field}.result k ≡ merge (fields a k) (fields b k) (fields c k) =\n'
    pf+='        cc only ('+', '.join('z'+str(i) for i in range(len(ops)))+') in\n'
    proof=replace(template('Proof.antt'),'    let side = zip','    exact ∙ (λ t. merge',pf)
    for fn,data in [('Extra.rt',code),('Extra.antt',spec),('Proof.antt',proof)]:
        target=d/fn
        if target.exists():
            if target.read_text()!=data:raise ValueError('local edits in '+str(target))
        else:target.write_text(data)

def main():
    p=argparse.ArgumentParser()
    p.add_argument('--emit',action='store_true')
    args=p.parse_args()
    O.mkdir(exist_ok=True,parents=True)
    counts,solutions=synth()
    candidates=[]
    for j,t in enumerate(solutions):
        for a,b in it.product(range(6),repeat=2):
            ops=network(t,a,b)
            size,depth=price(ops)
            candidates.append(dict(form=j,tree=describe(t),low=a,high=b,ops=size,depth=depth,id=''))
    order=sorted(candidates,key=lambda r:(r['ops'],r['depth'],r['form'],r['low'],r['high']))
    choices=[]
    for r in order:
        if not any(c['form']==r['form'] for c in choices):choices.append(r)
        if len(choices)==14:break
    for r in order:
        if len(choices)>=18:break
        if r["low"]==r["high"]==3 and r not in choices:choices.append(r)
    chosen={}
    for i,r in enumerate(choices,1):
        code=network(solutions[r['form']],r['low'],r['high'])
        tag=r['id']=f'C{i:02d}'
        failed,_=evaluate(code)
        if failed:raise ValueError((tag,failed))
        chosen[tag]=code
    bad=chosen['C01'].copy()
    name,op,a,b=bad[-1]
    bad[-1]=(name,('o' if op=='a' else 'a'),a,b)
    failed,first=evaluate(bad)
    if not failed:raise ValueError('ineffective negative')
    chosen['C00']=bad
    if args.emit:
        for tag,net in chosen.items():emit(tag,net)
    for r in choices:print(r)
    print('C00 expected rejection',failed,'wrong outputs, first witness',first)
    (O/'circuits.json').write_text(json.dumps(dict(states=counts,expressions=[describe(t) for t in solutions],
        chosen=chosen,errors=failed,witness=first),indent=2)+'\n')
    with (O/'schedule.csv').open('w') as f:
        w=csv.DictWriter(f,list(candidates[0]))
        w.writeheader();w.writerows(candidates)
if __name__=='__main__':main()
