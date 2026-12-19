import numpy as np, json
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage
O='/private/tmp/claude-501/s/418375791096/scratchpad/'
T=json.load(open(O+'sil/target.json')); m=np.load(O+'sil/t2mask.npy')
F=lambda n: ImageFont.truetype('/System/Library/Fonts/Helvetica.ttc',n)
f,fs,fb=F(24),F(19),F(30)
L=560; TOP=150; Ww=260; Hh=TOP+L+190
def runs(r):
    d=np.diff(np.r_[0,r.astype(int),0]); return list(zip(np.where(d==1)[0],np.where(d==-1)[0]))
S0,W1=252,600; k=L/(W1-S0); half={}
for y in range(222,640):
    rr=[(a,b) for a,b in runs(m[y]) if b>740 and a>690] if y>=296 else None
    if rr: a,b=rr[-1]
    else: b=max(bb for aa,bb in runs(m[y])); a=b-2*(b-730)
    if b>a: half[y]=(b-a)/2
def poly(xs,Lh,Rh,Lmm):
    sc=L/Lmm; ok=(Lh>0.5)&(Rh>0.5); xs,Lh,Rh=xs[ok],Lh[ok],Rh[ok]
    return [(Ww/2+r*sc,TOP+x*sc) for x,r in zip(xs,Rh)]+[(Ww/2-l*sc,TOP+x*sc) for x,l in zip(xs[::-1],Lh[::-1])]
def fill(pts):
    im=Image.new('L',(Ww,Hh),0); ImageDraw.Draw(im).polygon(pts,fill=255); return np.asarray(im)>0
def t2():
    im=Image.new('L',(Ww,Hh),0); d=ImageDraw.Draw(im)
    for y,h in half.items():
        yy=TOP+(y-S0)*k; d.rectangle([Ww/2-h*k,yy,Ww/2+h*k,yy+k],fill=255)
    return ndimage.binary_closing(np.asarray(im)>0,iterations=2)
ol=lambda mk,t=3: mk&~ndimage.binary_erosion(mk,iterations=t)
T2=t2(); T2o=ol(T2)
cols=[('T2',None,'T2 (photo)')]+[(p,v,lab) for p,lab in (('lymb','lymb'),('max','Max'),('mini','mini')) for v,lab in (('now',lab+' now'),('tgt',lab+' target'))]
B=Image.new('RGB',(Ww*len(cols)+100,Hh+120),(236,237,240)); d=ImageDraw.Draw(B)
for i,(p,v,lab) in enumerate(cols):
    x0=70+i*Ww; rgb=np.zeros((Hh,Ww,4),np.uint8)
    if p=='T2': rgb[T2]=(150,118,86,255)
    else:
        P=T[p]; xs=np.array(P['x']); Lmm=P['L']
        fl=fill(poly(xs,np.array(P['bL']),np.array(P['bR']),Lmm))
        sk=fill(poly(xs,np.array(P['sL' if v=='now' else 'tL']),np.array(P['sR' if v=='now' else 'tR']),Lmm))
        rgb[sk]=(44,46,52,255) if v=='now' else (58,74,104,255); rgb[fl&~ndimage.binary_erosion(fl,iterations=2)]=(150,154,162,255)
        rgb[T2o]=(226,60,40,255)
        for j,xj in P['J'].items():
            y=round(TOP+xj*L/Lmm); rgb[max(0,y-1):y+1, 6:Ww-6:6]=(110,112,118,255)
    im=Image.fromarray(rgb,'RGBA'); B.paste(im,(x0,60),im); d.text((x0+20,60+Hh-50),lab,fill=(30,30,34),font=f)
for y,t in ((TOP,'shoulder'),(TOP+L*(435-S0)/(W1-S0),'T2 elbow'),(TOP+L,'wrist')):
    d.line([(10,60+y),(B.width-10,60+y)],fill=(185,187,192),width=1); d.text((8,60+y-24),t,fill=(110,112,118),font=fs)
d.text((40,8),'lymb arms vs Booster T2: front view, hanging, shoulder to wrist at equal length',fill=(30,30,34),font=fb)
d.text((40,Hh+55),'dark: skin now   blue: target skin (skin only, >= 3 mm over the frame, tapering, no necks)   grey line: frame + motors   red: T2 traced   dotted: our elbow / wrist joints',fill=(80,82,88),font=fs)
d.text((40,Hh+82),'lymb skins and frames modelled; T2 from the front photo (shoulder cap approximate). One projection only; mini measured to its flange.',fill=(80,82,88),font=fs)
B.save(O+'sil/arm-study3.png'); print(B.size)
