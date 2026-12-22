// First fit check of the picked mini head shape (plain face, oval grille), simple boxes, head frame, millimetres. Not a CAD part.
// rustc -O oval_fit.rs && ./oval_fit
type P=[f64;3];fn dot(a:P,b:P)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}fn len(p:P)->f64{dot(p,p).sqrt()}fn norm(a:P)->P{let l=len(a).max(1e-12);[a[0]/l,a[1]/l,a[2]/l]}fn add(a:P,b:P,s:f64)->P{[a[0]+s*b[0],a[1]+s*b[1],a[2]+s*b[2]]}
fn ell(p:P,c:P,r:P)->f64{let q=add(p,c,-1.);let k0=len([q[0]/r[0],q[1]/r[1],q[2]/r[2]]);let k1=len([q[0]/r[0]/r[0],q[1]/r[1]/r[1],q[2]/r[2]/r[2]]);if k1<1e-9{-r[1]}else{k0*(k0-1.)/k1}}
fn smin(a:f64,b:f64,k:f64)->f64{let h=(k-(a-b).abs()).max(0.)/k;a.min(b)-h*h*h*k/6.}fn smax(a:f64,b:f64,k:f64)->f64{-smin(-a,-b,k)}
fn rbox(p:P,c:P,h:P,r:f64)->f64{let d:P=std::array::from_fn(|k|(p[k]-c[k]).abs()-h[k]+r);len([d[0].max(0.),d[1].max(0.),d[2].max(0.)])+d[0].max(d[1]).max(d[2]).min(0.)-r}
fn ss(a:f64,b:f64,x:f64)->f64{let t=((x-a)/(b-a)).clamp(0.,1.);t*t*(3.-2.*t)}fn gs(x:f64,w:f64)->f64{(-(x/w).powi(2)).exp()}
fn cap2(p:[f64;2],a:[f64;2],b:[f64;2],r:f64)->f64{let(u,v)=([p[0]-a[0],p[1]-a[1]],[b[0]-a[0],b[1]-a[1]]);let h=((u[0]*v[0]+u[1]*v[1])/(v[0]*v[0]+v[1]*v[1])).clamp(0.,1.);(u[0]-h*v[0]).hypot(u[1]-h*v[1])-r}
const XF:f64=49.;const EZ:f64=91.;fn ey(c:usize)->f64{if c==2{22.}else{19.}}
// lens outline in the front view, negative inside. 0: two soft sockets joined, 1: tall shield
fn sup(y:f64,z:f64,a:f64,b:f64,n:f64)->f64{((y.abs()/a).powf(n)+(z.abs()/b).powf(n)).powf(1./n)-1.}
fn dots(o:usize)->Vec<[f64;3]>{let mut v=vec![];let hex=|p:f64,a:f64,b:f64,r0:f64,v:&mut Vec<[f64;3]>|for j in -9i32..=9{for i in -12i32..=12{let y=p*(i as f64+if j%2!=0{0.5}else{0.});let z=p*0.866*j as f64;let q=(y/a).hypot(z/b);let r=r0*(1.-0.62*q.powf(1.6));if q<=1.0{v.push([y,z,r.max(0.6)])}}};
 match o{0=>hex(5.0,22.,11.,2.0,&mut v),1=>hex(4.6,15.5,15.5,1.9,&mut v),
 2=>for k in 0..42{let n=k as f64+0.6;let r=2.55*n.sqrt();let t=n*2.399963;let q=r/16.5;v.push([r*t.cos(),r*t.sin(),1.6-0.95*q.powf(1.4)])},
 3=>for k in 0..46{let n=k as f64+0.6;let r=2.7*n.sqrt();let t=n*2.399963;let q=r/18.3;v.push([1.27*r*t.cos(),0.74*r*t.sin(),1.3-0.65*q.powf(1.4)])},
 _=>{v.push([0.,0.,1.9]);for(i,&(n,r,s)) in [(6,4.9,1.6),(12,9.3,1.25),(18,13.2,0.9),(24,16.6,0.62)].iter().enumerate(){for k in 0..n{let t=(k as f64+0.5*(i%2) as f64)*6.283185/n as f64;v.push([r*t.cos(),r*t.sin(),s])}}}}v}
fn grille(o:usize,y:f64,z:f64)->f64{static D:std::sync::OnceLock<Vec<Vec<[f64;3]>>>=std::sync::OnceLock::new();let d=D.get_or_init(||(0..5).map(dots).collect());let bx=(y.abs()-26.).max(z.abs()-19.);if bx>1.{return bx}d[o].iter().map(|q|(y-q[0]).hypot(z-q[1])-q[2]).fold(9e9,f64::min)}
fn body(p:P)->f64{let y=p[1].abs();let(x,z)=(p[0],p[2]);
 let side=len([x+14.,y+247.,z-91.])-300.;let top=len([x+15.,p[1],z+146.])-300.;let back=len([x-123.,p[1],z-91.])-200.;
 let mut d=smax(side,top,7.);d=smax(d,back,9.);
 for (v,k) in [(0.707*(y+z)-129.5,9.),(0.5*x+0.866*z-139.6,9.),(-0.6*x+0.8*z-147.,12.),(0.954*y-0.3*z-29.6,9.),(0.707*(y-x)-76.5,12.)]{d=smax(d,v,k)}d}
fn egg(p:P)->f64{let x=p[0]+14.;let f=ss(-30.,25.,x);let n=2.25+0.75*f;let b=53.5;let h=(((x/(62.8+11.2*ss(-5.,45.,x))).abs()+1e-6).powf(n)+((p[1]/b).abs()+1e-6).powf(n)).powf(1./n);let z=p[2]-91.;let(c,m)=if z>0.{(62.5,2.25)}else{(67.,2.7)};let r=(h.powf(m)+((z/c).abs()+1e-6).powf(m)).powf(1./m);(r-1.)*len(p2(p))*0.93/r.max(0.4)}fn p2(p:P)->P{[p[0]+14.,p[1],p[2]-91.]}
fn outl(c:usize,y:f64,z:f64)->f64{let y=y.abs();let a=z-(129.-0.0035*y*y);let b=70.-z+0.003*y*y;let s=y-47.5;let t=0.93*y-0.37*z-9.5;smax(smax(smax(a,b,14.),s,26.),t,16.)}
fn face(c:usize,y:f64,z:f64)->f64{if c==2{sup(y,z-91.,43.,24.,2.6)*24.}else{outl(c,y,z)}}
fn map(cc:usize,rl:f64,p:P)->(f64,u8){let c=0usize;let o=cc%10;let q=[p[0],p[1].abs(),p[2]];let nx=if cc>=100{-4.}else{4.};let bq=[p[0]-nx,p[1],p[2]-2.5];let ball=(len(bq)-37.).max(p[2]-30.).max(-12.-p[2]);let col=smax((bq[0].hypot(bq[1])-46.-(5.-p[2]).max(0.)*0.25),p[2]-5.,3.).max(-14.-p[2]).max(-(bq[0].hypot(bq[1])-41.4));let nk=ball.min(col*0.7);let rough=rbox(p,[-13.,0.,93.],[66.,56.,64.],10.);if rough>12.{return if nk<rough-5.{(nk,5)}else{(rough-5.,0)}}
 let mut d={let w=0.30;w*egg(p)+(1.-w)*body(p)};
 let g=(p[0]-XF+260.).hypot(p[1])-260.;let sc=90./rl;let e=25.;let xs=|y:f64|XF-260.+(67600.-y*y as f64).sqrt();let l=outl(c,p[1],p[2]);{let j=if c==0{0.}else{5.5};let q=p[1]/30.;let cut=g-0.6-j*ss(62.,47.,p[2])*(-q*q).exp();d=smax(d,cut,10.);let(o,k)=if c==0{(14.6,6.)}else{(12.4,6.)};d=smax(d,0.46*p[0]-0.888*p[2]+o,k);let jaw=0.80*p[1].abs()+0.34*p[0]-0.50*p[2]-(if c==0{20.0}else{17.0});d=smax(d,jaw,9.);}
 let mut dark=false;
 // back edge over the nape: warm air out below
 if p[0]< -20.{let s=62.-0.004*p[1]*p[1]-p[2];let on=1.-ss(-52.,-28.,p[0]);d+=if s>0.{5.*ss(0.,2.6,s)*on}else{-0.9*gs(s,10.)*on};dark|=s>0.&&s<4.2*on&&on>0.12}
 
 d=smax(d,33.-p[2],2.5);
 // round side vents: an open ring around a printed disc, 2 x 700 mm2 on the mini
 if p[1].abs()>25.{let(x,z)=(p[0]+11.,p[2]-109.);let hole=x.hypot(z)-21.; let hole=hole.abs()-0.45;let o=0;
 let c1=hole.max(if o==0{-d-1.6}else{-d-5.});if o>0&&hole<0.25&&d> -5.4&&-c1>d+0.3{dark=true}d=smax(d,-c1,if o==0{0.4}else{0.8});}
 // seam between face part and back part
 {let q=p[0]-13.-0.22*(p[2]-91.);let c1=(q.abs()-0.5).max(-d-0.9);d=smax(d,-c1,0.5);}
 // camera, millimetres from the maker's models: lens 14 across, 18.5 long, board 26 x 26, 28 deep over all
 if p[0]>25.{let(y,z)=(p[1].abs(),p[2]-69.);let _=y;let h=if d.abs()>7.{9.}else{grille(cc%10,p[1],z)};
  if h<0.15&&d> -5.&&d< -0.35{dark=true}d=smax(d,-(h.max(-d-5.)),0.4);}
 let er=(q[1]-e).hypot(p[2]-107.)*sc;let xl=xs(e+7./sc)-0.5/sc;let u=(p[0]-xl)*sc; // er,u in real mm, u=0 lens front
 let dish=((er-7.7-2.1*u.max(0.))/2.33).max(-u-26.);let d0=d;d=smax(d,-dish/sc,0.5);
 let bore=(er-if u> -1.{6.}else if u> -2.{5.5}else{5.0}).max(-u-3.5);
 let mut lens=smax(er-7.,u,0.5).max(-u-5.3);lens=lens.max(-bore).min((er-6.).max(u+5.).max(-u-18.5));
 let glass=len([(u+5.2)/3.4,er/5.3,0.])-1.;let gl=glass*3.2/sc;
 let mut b=(d*0.7,if dark{2}else{0});
 if cc>=20&&cc<30{let cl=p[1]-e;if d>-2.5{}b.0=smax(d,-(d0+2.5),0.2)*0.7;b.0=b.0.max(cl*0.98);
  let bx=|lo:P,hi:P|rbox(p,std::array::from_fn(|k|(lo[k]+hi[k])/2.),std::array::from_fn(|k|(hi[k]-lo[k])/2.),0.6).max(cl);
  let mut put=|v:f64,m:u8|if v<b.0{b=(v,m)};
  put(((p[0]-4.).hypot(p[1])-27.).max(p[2]-93.5).max(36.-p[2]).max(cl),6);
  for x in [-20.5,-0.5]{put(((p[0]-x).hypot(p[2]-107.)-9.).max(p[1].abs()-35.).max(cl),7)}put(((p[0]+10.5).hypot(p[2]-125.)-9.).max(p[1].abs()-35.).max(cl),7);
  put(bx([-35.2,-28.,46.5],[-33.6,28.,131.5]),8);put(bx([-45.,-25.1,54.],[-35.2,25.1,124.]),9);put(bx([-59.,-25.1,54.],[-45.,25.1,124.]),4);
  put(bx([xl-23.7,e-13.,94.],[xl-22.5,e+13.,120.]),8);put(bx([xl-28.,e-10.,114.5],[xl-23.7,e+10.,119.5]),9);
  put((er-8.5).max(u+13.).max(-u-22.5).max(cl),9);put((er-7.).max(u).max(-u-18.5).max(cl).max(-bore),2);}
 else if lens/sc<b.0{b=(lens*0.9/sc,2)}
 if cc<20||cc>=30{if gl<b.0{b=(gl*0.8,1)}}else if gl.max(p[1]-e)<b.0{b=(gl.max(p[1]-e),1)}
 if nk<b.0&&(cc<20||cc>=30){b=(nk,5)}b}
fn light(c:usize,p:P,_v:P)->f64{let e=25.;0.10*gs((p[1].abs()-e-1.6).hypot(p[2]-109.),0.8)+0.006}
fn env(r:P)->P{let up=0.5+0.5*r[2];let win=ss(0.10,0.16,r[2]-0.25*r[1])*ss(0.62,0.52,r[2]-0.25*r[1]);let b=0.06+0.20*up.powi(2)+1.1*win;[b,b*1.01,b*1.04]}

fn hull(p:P)->f64{let g=(p[0]-XF+260.).hypot(p[1])-260.;let mut d=0.30*egg(p)+0.70*body(p);d=smax(d,g-0.6,10.);d=smax(d,0.46*p[0]-0.888*p[2]+18.2,6.);d=smax(d,0.80*p[1].abs()+0.34*p[0]-0.50*p[2]-20.,9.);smax(d,33.-p[2],2.5)}
const N:[usize;3]=[136,112,126];const O:[f64;3]=[-80.,-56.,30.];
fn main(){let id=|i:usize,j:usize,k:usize|(i*(N[1]+1)+j)*(N[2]+1)+k;
 let cam=|s:f64|if s>0.{([10.5,12.,94.],[46.6,38.,120.])}else{([10.5,-38.,94.],[46.6,-12.,120.])};let(ca,cb)=(cam(1.),cam(-1.));
 let bx:Vec<(&str,P,P)>=vec![("lower cells",[-31.,-37.,97.],[10.,37.,117.]),("upper cell",[-15.,-35.,117.],[-6.,35.,135.5]),("computer board",[-35.2,-28.,46.5],[-33.6,28.,131.5]),("module",[-45.,-25.,54.],[-35.2,25.,124.]),("heatsink, 12 mm fins",[-59.,-25.,54.],[-45.,25.,124.]),("plugs",[-8.,-41.,37.],[11.9,41.,92.]),("plugs 4 mm higher",[-8.,-41.,41.],[11.9,41.,96.]),("strip rear",[-23.2,-34.,117.],[-15.,34.,133.]),("strip front",[-6.,-30.,117.],[-1.,30.,133.]),("camera left with cable",ca.0,ca.1),("camera right",cb.0,cb.1),("speaker",[37.,-14.,55.],[45.5,14.,83.])];
 println!("wall 2.5. Smallest distance of each box to the OUTER surface:");
 for (n,l,h) in &bx{let mut m=(9e9f64,[0.;3]);for i in 0..=12{for j in 0..=12{for k in 0..=12{if [i,j,k].iter().any(|&q|q==0||q==12){let p=[l[0]+(h[0]-l[0])*i as f64/12.,l[1]+(h[1]-l[1])*j as f64/12.,l[2]+(h[2]-l[2])*k as f64/12.];let d=-hull(p)/ {let e=0.2;let gr=len(std::array::from_fn(|a|{let mut u=p;let mut v=p;u[a]+=e;v[a]-=e;(hull(u)-hull(v))/(2.*e)}));gr.max(0.5)};if d<m.0{m=(d,p)}}}}}println!("  {n:24} {:5.1} at {:.0} {:.0} {:.0}",m.0,m.1[0],m.1[1],m.1[2])}
 let tun:[(&str,P,P);2]=[("",[-32.,35.,97.],[12.,60.,136.]),("",[-32.,-60.,97.],[12.,-35.,136.])];
 for second in [false,true]{let mut sat=vec![0i32;(N[0]+1)*(N[1]+1)*(N[2]+1)];
 for i in 0..N[0]{for j in 0..N[1]{for k in 0..N[2]{let p=[O[0]+i as f64+0.5,O[1]+j as f64+0.5,O[2]+k as f64+0.5];let mut bad=hull(p)> -3.0||(p[2]<94.5&&(p[0]-4.).hypot(p[1])<28.);if !bad{for(q,b) in bx.iter().chain(tun.iter()).enumerate(){if q==6{continue}if (0..3).all(|a|p[a]>b.1[a]-1.&&p[a]<b.2[a]+1.){bad=true;break}}}
  let v=bad as i32;sat[id(i+1,j+1,k+1)]=v+sat[id(i,j+1,k+1)]+sat[id(i+1,j,k+1)]+sat[id(i+1,j+1,k)]-sat[id(i,j,k+1)]-sat[id(i,j+1,k)]-sat[id(i+1,j,k)]+sat[id(i,j,k)]}}}
 let list:Vec<(&str,[usize;3])>=if second{vec![("board 40x30x9 upright, thin in x, wide",[9,40,30]),("board thin in x, tall",[9,30,40]),("board thin in y",[40,9,30]),("board thin in y, tall",[30,9,40]),("board flat, long in x",[40,30,9]),("board flat, long in y",[30,40,9])]}else{vec![("fan 60x25 thin in x",[25,60,60]),("fan thin in y",[60,25,60]),("fan flat",[60,60,25]),("fan 50x50x10 thin in x",[10,50,50]),("fan 50 flat",[50,50,10]),("fan 50 thin in y",[50,10,50]),("blower 50x50x15 thin in x",[15,50,50]),("blower thin in y",[50,15,50]),("blower flat",[50,50,15])]};
 for(n,b) in list{let mut c=0;let mut lo=[9999i32;3];let mut hi=[-9999i32;3];for i in 0..N[0].saturating_sub(b[0]){for j in 0..N[1]-b[1]{for k in 0..N[2]-b[2]{let(a,e,f)=(i+b[0],j+b[1],k+b[2]);let t=sat[id(a,e,f)]-sat[id(i,e,f)]-sat[id(a,j,f)]-sat[id(a,e,k)]+sat[id(i,j,f)]+sat[id(i,e,k)]+sat[id(a,j,k)]-sat[id(i,j,k)];if t==0{c+=1;for(q,v) in [i,j,k].iter().enumerate(){let v=*v as i32+O[q] as i32;lo[q]=lo[q].min(v);hi[q]=hi[q].max(v)}}}}}println!("  {n:40} {} spots{}",c,if c>0{format!(", low corner x {}..{} y {}..{} z {}..{}",lo[0],hi[0],lo[1],hi[1],lo[2],hi[2])}else{String::new()})}}
}