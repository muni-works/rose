import re,sys,csv
L=open(sys.argv[1]).read().split('\n')
s=[i for i,l in enumerate(L) if '2.4 Pin Number List' in l][-1]
e=[i for i,l in enumerate(L) if l.startswith('Chapter 3')][-1]
WM={'td',',L','o.','C','gy','lo','no','ch','Te','YY','H'}
BALL=re.compile(r'^[A-HJ-NPR-Y]{1,2}\d{1,2}$')
out={}; last=[None,None]; rstart=56
for l in L[s+2:e]:
    if 'Copyright' in l or 'Datasheet' in l or 'Pin Name' in l or 'Table 2-1' in l: continue
    toks=[(m.start(),m.group()) for m in re.finditer(r'\S+',l) if m.group() not in WM]
    if not toks: continue
    pairs=[]
    for i,(p,t) in enumerate(toks):
        if BALL.match(t) and i>0 and not BALL.match(toks[i-1][1]):
            pairs.append((toks[i-1][0],toks[i-1][1],t))
    names={pp for pp,_,_ in pairs}
    if len(pairs)==2: rstart=pairs[1][0]
    for pp,n,b in pairs:
        col=0 if pp<rstart-3 else 1
        out[b]=n; last[col]=b
    used={pp for pp,_,_ in pairs}|{p for p,t in toks if BALL.match(t)}
    for p,t in toks:
        if p in used: continue
        col=0 if p<rstart-3 else 1
        if last[col]: out[last[col]]+=t
w=csv.writer(sys.stdout); w.writerow(['ball','name'])
def key(b):
    m=re.match(r'([A-Z]+)(\d+)',b); return (len(m[1]),m[1],int(m[2]))
for b in sorted(out,key=key): w.writerow([b,out[b]])
print(len(out),file=sys.stderr)
