// Rough look study: quiet skull shell (printed) with one single-curved lens as the face. Mini units; the full size is the same shape times 1.45 with the lens keeping its real radius.
// usage: mix out.ppm tile_px
type P=[f64;3];fn dot(a:P,b:P)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}fn len(p:P)->f64{dot(p,p).sqrt()}fn norm(a:P)->P{let l=len(a).max(1e-12);[a[0]/l,a[1]/l,a[2]/l]}fn add(a:P,b:P,s:f64)->P{[a[0]+s*b[0],a[1]+s*b[1],a[2]+s*b[2]]}
fn ell(p:P,c:P,r:P)->f64{let q=add(p,c,-1.);let k0=len([q[0]/r[0],q[1]/r[1],q[2]/r[2]]);let k1=len([q[0]/r[0]/r[0],q[1]/r[1]/r[1],q[2]/r[2]/r[2]]);if k1<1e-9{-r[1]}else{k0*(k0-1.)/k1}}
const CHIN:f64=8.;fn und(x:f64)->f64{33.}
fn smin(a:f64,b:f64,k:f64)->f64{let h=(k-(a-b).abs()).max(0.)/k;a.min(b)-h*h*h*k/6.}fn smax(a:f64,b:f64,k:f64)->f64{-smin(-a,-b,k)}
fn rbox(p:P,c:P,h:P,r:f64)->f64{let d:P=std::array::from_fn(|k|(p[k]-c[k]).abs()-h[k]+r);len([d[0].max(0.),d[1].max(0.),d[2].max(0.)])+d[0].max(d[1]).max(d[2]).min(0.)-r}
fn ss(a:f64,b:f64,x:f64)->f64{let t=((x-a)/(b-a)).clamp(0.,1.);t*t*(3.-2.*t)}fn gs(x:f64,w:f64)->f64{(-(x/w).powi(2)).exp()}
fn cap2(p:[f64;2],a:[f64;2],b:[f64;2],r:f64)->f64{let(u,v)=([p[0]-a[0],p[1]-a[1]],[b[0]-a[0],b[1]-a[1]]);let h=((u[0]*v[0]+u[1]*v[1])/(v[0]*v[0]+v[1]*v[1])).clamp(0.,1.);(u[0]-h*v[0]).hypot(u[1]-h*v[1])-r}
static LV:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);fn lv(n:usize)->bool{LV.load(std::sync::atomic::Ordering::Relaxed)>=n}static EAR:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);fn ear(u:f64,v:f64)->f64{match EAR.load(std::sync::atomic::Ordering::Relaxed){1=>grille(1,u/0.92,v/0.92)*0.92,2=>grille(0,v/0.85,u/0.85)*0.85,3=>grille(0,u/0.85,v/0.85)*0.85,_=>9.}}
fn pk<T>(n:usize,a:T,b:T)->T{if lv(n){a}else{b}}
const MZ:f64=63.;const MK:f64=0.85;const XF:f64=49.;const EZ:f64=91.;fn ey(c:usize)->f64{if c==2{22.}else{19.}}
// lens outline in the front view, negative inside. 0: two soft sockets joined, 1: tall shield
fn sup(y:f64,z:f64,a:f64,b:f64,n:f64)->f64{((y.abs()/a).powf(n)+(z.abs()/b).powf(n)).powf(1./n)-1.}
fn dots(o:usize)->Vec<[f64;3]>{let mut v=vec![];let hex=|p:f64,a:f64,b:f64,r0:f64,v:&mut Vec<[f64;3]>|for j in -9i32..=9{for i in -12i32..=12{let y=p*(i as f64+if j%2!=0{0.5}else{0.});let z=p*0.866*j as f64;let q=(y/a).hypot(z/b);let r=r0*(1.-0.62*q.powf(1.6));if q<=1.0{v.push([y,z,r.max(0.6)])}}};
 match o{0=>hex(5.0,22.,11.,2.0,&mut v),1=>hex(4.6,15.5,15.5,1.9,&mut v),
 2=>for k in 0..42{let n=k as f64+0.6;let r=2.55*n.sqrt();let t=n*2.399963;let q=r/16.5;v.push([r*t.cos(),r*t.sin(),1.6-0.95*q.powf(1.4)])},
 3=>for k in 0..46{let n=k as f64+0.6;let r=2.7*n.sqrt();let t=n*2.399963;let q=r/18.3;v.push([1.27*r*t.cos(),0.74*r*t.sin(),1.3-0.65*q.powf(1.4)])},
 _=>{v.push([0.,0.,1.9]);for(i,&(n,r,s)) in [(6,4.9,1.6),(12,9.3,1.25),(18,13.2,0.9),(24,16.6,0.62)].iter().enumerate(){for k in 0..n{let t=(k as f64+0.5*(i%2) as f64)*6.283185/n as f64;v.push([r*t.cos(),r*t.sin(),s])}}}}v}
fn grille(o:usize,y:f64,z:f64)->f64{static D:std::sync::OnceLock<Vec<Vec<[f64;3]>>>=std::sync::OnceLock::new();let d=D.get_or_init(||(0..5).map(dots).collect());let bx=(y.abs()-26.).max(z.abs()-19.);if bx>1.{return bx}d[o].iter().map(|q|(y-q[0]).hypot(z-q[1])-q[2]).fold(9e9,f64::min)}
thread_local!{static BK:std::cell::Cell<S> =const{std::cell::Cell::new(S{b:0.,c:0.,w:0.,n:5.,e:62.})};}#[derive(Clone,Copy)]struct S{b:f64,c:f64,w:f64,n:f64,e:f64}
fn body(p:P)->f64{let s=BK.get();let y=p[1].abs();let(x,z)=(p[0],p[2]);let side=len([x+14.,y+247.,z-91.])-300.;let top=len([x+15.,p[1],z+146.])-300.;let back=len([x-123.+s.b,p[1],z-91.])-200.;
 let mut d=smax(side,top,7.);d=smax(d,back,9.);
 for (v,k) in [(0.707*(y+z)-129.5-pk(4,1.8,0.),pk(4,20.,9.)),(0.5*x+0.866*z-139.6-pk(4,1.8,0.),pk(4,20.,9.)),(-0.6*x+0.8*z-147.-0.6*s.b-s.c-pk(3,2.,0.),pk(3,26.,12.)),(0.46*x-0.888*z+20.4-9.-17.8,7.),(0.954*y-0.3*z-29.6-s.w-pk(1,3.,0.),pk(1,26.,9.)),(0.707*(y-x)-76.5-0.707*s.b-s.c,12.)]{d=smax(d,v,k)}d}
fn egg(p:P)->f64{let s=BK.get();let x=p[0]+14.;let f=ss(-30.,25.,x);let n=2.25+0.75*f;let b=53.5;let rear=if x<0.{62.8+s.b+s.c}else{62.8+11.2*ss(-5.,45.,x)};let h=(((x/rear).abs()+1e-6).powf(n)+((p[1]/b).abs()+1e-6).powf(n)).powf(1./n);let z=p[2]-91.;let(c,m)=if z>0.{(62.5,2.25)}else{(67.+14.*ss(0.,45.,p[0]),2.7)};let r=(h.powf(m)+((z/c).abs()+1e-6).powf(m)).powf(1./m);(r-1.)*len([x,p[1],z])*0.93/r.max(0.4)}
fn outl(c:usize,y:f64,z:f64)->f64{let y=y.abs();let a=z-(129.-0.0035*y*y);let b=70.-z+0.003*y*y;let s=y-47.5;let t=0.93*y-0.37*z-9.5;smax(smax(smax(a,b,14.),s,26.),t,16.)}
fn face(c:usize,y:f64,z:f64)->f64{if c==2{sup(y,z-91.,43.,24.,2.6)*24.}else{outl(c,y,z)}}
fn map(cc:usize,rl:f64,p:P)->(f64,u8){let c=0usize;let o=cc%10;let q=[p[0],p[1].abs(),p[2]];let nx=if cc>=100{-4.}else{4.};let bq=[p[0]-nx,p[1],p[2]-2.5];let ball=(len(bq)-37.).max(p[2]-30.).max(-12.-p[2]);let col=smax((bq[0].hypot(bq[1])-46.-(5.-p[2]).max(0.)*0.25),p[2]-5.,3.).max(-14.-p[2]).max(-(bq[0].hypot(bq[1])-41.4));let nk=ball.min(col*0.7);let rough=rbox(p,[-13.,0.,93.],[66.,56.,64.],10.);if rough>70.{return if cc!=HO&&nk<rough-5.{(nk,5)}else{(rough-5.,0)}}
 let mut d={let w=pk(1,0.48,0.30);w*egg(p)+(1.-w)*body(p)};
 let sc0=0;let g=(p[0]-XF+260.).hypot(p[1])-260.;let sc=90./rl;let e=25.;let xs=|y:f64|XF-260.+(67600.-y*y as f64).sqrt();let l=outl(c,p[1],p[2]);{let j=if c==0{0.}else{5.5};let q=p[1]/30.;let cut=g-0.6-j*ss(62.,47.,p[2])*(-q*q).exp();d=smax(d,cut-pk(4,1.2,0.),pk(4,17.,10.));let(o,k)=if c==0{(18.2-17.8,6.)}else{(12.4,6.)};d=smax(d,0.46*p[0]-0.888*p[2]+o,k);let jaw=0.80*p[1].abs()+0.34*p[0]-0.50*smax(p[2],44.7+0.23*p[2],14.)-(if c==0{20.0}else{17.0});d=smax(d,jaw-pk(1,4.,0.),pk(1,34.,9.));}
 let mut dark=false;
 // back edge over the nape: warm air out below
 if !lv(3)&&p[0]< -20.{let k=BK.get();let s=k.e-0.004*p[1]*p[1]-p[2];let on=1.-ss(-52.,-28.,p[0]);d+=if s>0.{k.n*ss(0.,2.6,s)*on}else{-0.9*gs(s,10.)*on};dark|=s>0.&&s<4.2*on&&on>0.12}
 
 d=smax(d,rise(p),2.5+11.5*ss(22.,46.,p[0])+pk(3,11.*ss(-25.,-55.,p[0]),0.)+pk(2,9.*ss(22.,40.,p[1].abs())*(1.-0.6*ss(22.,46.,p[0])),0.));
 if p[0]< -60.&&BK.get().b>5.&&d.abs()<9.{let(y,z)=(p[1],p[2]-90.);let row=(z/8.).round().clamp(-3.,3.);let hw=(29.5f64*29.5-(row*8.).powi(2)).sqrt()-2.5;let h=(y.abs()-hw).max(0.).hypot(z-row*8.)-2.5;if h<0.15&&d> -6.&&d< -0.4{dark=true}d=smax(d,-(h.max(-d-6.)),0.5);}
 // round side vents: an open ring around a printed disc, 2 x 700 mm2 on the mini
 if !lv(2)&&p[1].abs()>25.{let(x,z)=(p[0]+11.,p[2]-109.);let hole=x.hypot(z)-21.; let hole=hole.abs()-0.45;let o=0;
 let c1=hole.max(if o==0{-d-1.6}else{-d-5.});if o>0&&hole<0.25&&d> -5.4&&-c1>d+0.3{dark=true}d=smax(d,-c1,if o==0{0.4}else{0.8});}
 if lv(2)&&p[1].abs()>25.&&d.abs()<7.{let h=ear(p[0]+14.,p[2]-100.);if h<0.15&&d> -5.&&d< -0.35{dark=true}d=smax(d,-(h.max(-d-5.)),0.4);}
 // seam between face part and back part
 {let q=pk(2,p[0]-17.,p[0]-13.-0.22*(p[2]-91.));let c1=(q.abs()-0.5).max(-d-0.9);d=smax(d,-c1,0.5);}
 // camera, millimetres from the maker's models: lens 14 across, 18.5 long, board 26 x 26, 28 deep over all
 if p[0]>25.{let(y,z)=(p[1].abs(),p[2]-MZ);let _=y;let h=if d.abs()>7.{9.}else{{let k=MK;grille(cc%10,p[1]/k,z/k)*k}};
  if h<0.15&&d> -5.&&d< -0.35{dark=true}d=smax(d,-(h.max(-d-5.)),0.4);}
 let er=(q[1]-e).hypot(p[2]-107.)*sc;let xl=xs(e+7./sc)-0.5/sc;let u=(p[0]-xl)*sc; // er,u in real mm, u=0 lens front
 let dish=pk(5,(er-7.5-0.75*u.max(0.))/1.25,(er-7.7-2.1*u.max(0.))/2.33).max(-u-26.);let d0=d;d=smax(d,-dish/sc,0.5);
 if sc>1.2&&er<10.6&&u> -6.&&d> -4.{dark=true}let bore=(er-if u> -1.{6.}else if u> -2.{5.5}else{5.0}).max(-u-3.5);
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
 if cc!=HO&&nk<b.0&&(cc<20||cc>=30){b=(nk,5)}b}
fn light(c:usize,p:P,_v:P)->f64{let e=25.;0.10*gs((p[1].abs()-e-1.6).hypot(p[2]-109.),0.8)+0.006}
fn env(r:P)->P{let up=0.5+0.5*r[2];let win=ss(0.10,0.16,r[2]-0.25*r[1])*ss(0.62,0.52,r[2]-0.25*r[1]);let b=0.06+0.20*up.powi(2)+1.1*win;[b,b*1.01,b*1.04]}
fn diff(l:usize){let b=std::fs::read("head2.bin").unwrap();BK.set(S{b:0.,c:0.,w:0.,n:6.,e:57.});LV.store(l,std::sync::atomic::Ordering::Relaxed);let f=|i:usize|f32::from_le_bytes([b[4*i],b[4*i+1],b[4*i+2],b[4*i+3]]) as f64;let n=b.len()/76;let mut v:Vec<(f64,P)>=vec![];for t in (0..n).step_by(5){if f(19*t+18)!=0.{continue}let p=[f(19*t),f(19*t+1),f(19*t+2)];if p[0]< -52.&&p[2]<60.{continue}if p[0]>40.&&((p[1].abs()-25.).hypot(p[2]-107.)<16.||p[2]<76.&&p[2]>50.&&p[1].abs()<26.){continue}let d=headonly(p).0/0.7;let g:P=std::array::from_fn(|k|{let mut a=p;let mut c=p;a[k]+=0.5;c[k]-=0.5;headonly(a).0-headonly(c).0});let q=(g[0]*g[0]+g[1]*g[1]+g[2]*g[2]).sqrt()/0.7;if q>0.5{v.push((d/q,p))}}v.sort_by(|a,b|b.0.partial_cmp(&a.0).unwrap());let m=v.len();println!("level {l}: smaller by at most {:.1} at {:.0?}, 95% below {:.1}; bigger by at most {:.1} at {:.0?}",v[m/500].0,v[m/500].1,v[m/20].0,-v[m-1-m/500].0,v[m-1-m/500].1)}
fn main0(){if let Some(l)=std::env::args().nth(4){EAR.store(l.parse().unwrap(),std::sync::atomic::Ordering::Relaxed)}
 if std::env::args().nth(1).as_deref()==Some("area"){for (n,o,k) in [("round",1,0.92),("oval",0,0.85)]{let v=dots(o);println!("{n}: {} holes, {:.0} mm2 per side, biggest {:.1} smallest {:.1} mm",v.len(),v.iter().map(|q|3.14159*(q[2]*k).powi(2)).sum::<f64>(),v.iter().map(|q|2.*k*q[2]).fold(0.,f64::max),v.iter().map(|q|2.*k*q[2]).fold(9.,f64::min))}return}
 if std::env::args().nth(1).as_deref()==Some("diff"){for l in [0,1,3,5]{diff(l)}return}if let Some(l)=std::env::args().nth(3){LV.store(l.parse().unwrap(),std::sync::atomic::Ordering::Relaxed)}BK.set(S{b:0.,c:0.,w:0.,n:6.,e:57.});let h:f64=std::env::args().nth(2).unwrap().parse().unwrap();let(lo,hi)=([-84.0f64,-60.,18.],[56.0f64,60.,156.]);let n:[usize;3]=std::array::from_fn(|k|((hi[k]-lo[k])/h).ceil() as usize+1);
 let ps=|i:usize,j:usize,k:usize|[lo[0]+i as f64*h,lo[1]+j as f64*h,lo[2]+k as f64*h];let fd=|p:P|{let(d,m)=map(0,90.,p);let d=if m==5{d.max(9.)}else{d};(d,m)};
 let sl=std::sync::Mutex::new(vec![vec![];n[0]]);let nx=std::sync::atomic::AtomicUsize::new(0);std::thread::scope(|s|{for _ in 0..6{s.spawn(||{BK.set(S{b:0.,c:0.,w:0.,n:6.,e:57.});loop{let i=nx.fetch_add(1,std::sync::atomic::Ordering::Relaxed);if i>=n[0]{break}let mut v=Vec::with_capacity(n[1]*n[2]);for j in 0..n[1]{for k in 0..n[2]{v.push(headonly(ps(i,j,k)).0)}}sl.lock().unwrap()[i]=v}});}});let v=sl.into_inner().unwrap();let _=&fd;
 let o=[[0,0,0],[1,0,0],[1,1,0],[0,1,0],[0,0,1],[1,0,1],[1,1,1],[0,1,1]];let tt=[[0,5,1,6],[0,1,2,6],[0,2,3,6],[0,3,7,6],[0,7,4,6],[0,4,5,6]];let mut out:Vec<u8>=vec![];
 for i in 0..n[0]-1{for j in 0..n[1]-1{for k in 0..n[2]-1{let c:[f64;8]=std::array::from_fn(|q|v[i+o[q][0]][(j+o[q][1])*n[2]+k+o[q][2]]);let s=c.iter().filter(|x|**x<0.).count();if s==0||s==8{continue}
  for t in tt{let a:Vec<usize>=t.iter().cloned().filter(|&q|c[q]<0.).collect();let b:Vec<usize>=t.iter().cloned().filter(|&q|c[q]>=0.).collect();if a.is_empty()||b.is_empty(){continue}
   let e=|x:usize,y:usize|{let u=c[x]/(c[x]-c[y]);let p=ps(i+o[x][0],j+o[x][1],k+o[x][2]);let q=ps(i+o[y][0],j+o[y][1],k+o[y][2]);let r:P=std::array::from_fn(|m|p[m]+u*(q[m]-p[m]));r};
   let ts:Vec<[P;3]>=if a.len()==1{vec![[e(a[0],b[0]),e(a[0],b[1]),e(a[0],b[2])]]}else if b.len()==1{vec![[e(a[0],b[0]),e(a[1],b[0]),e(a[2],b[0])]]}else{let(p,q,r,s)=(e(a[0],b[0]),e(a[0],b[1]),e(a[1],b[1]),e(a[1],b[0]));vec![[p,q,r],[p,r,s]]};
   for t in ts{let m=headonly(std::array::from_fn(|k|(t[0][k]+t[1][k]+t[2][k])/3.)).1;for p in t{for x in p{out.extend((x as f32).to_le_bytes())}}for p in t{let g:P=std::array::from_fn(|k|{let mut a=p;let mut b=p;a[k]+=0.3;b[k]-=0.3;headonly(a).0-headonly(b).0});let g=norm(g);for x in g{out.extend((x as f32).to_le_bytes())}}out.extend((m as f32).to_le_bytes())}}}}}
 std::fs::write(std::env::args().nth(1).unwrap(),out).unwrap()}
// Underside rising away from the neck's opening towards the four corners. ph: direction from the neck's middle, 0 front or back, 90 side. The slope makes up for the nod's tilt there: sin(slope) = 0.342 cos(ph) - c, faded in from 6 to 26 degrees so chin and back stay straight in the middle.
static RISE:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
fn ropen(c:f64,s:f64)->f64{let(mut a,mut b)=(20.0f64,50.0f64);for _ in 0..22{let r=(a+b)/2.;let q=(r*c).hypot(17.);if (q/43.).powf(2.5)+(r*s/33.).powf(2.5)<1.{a=r}else{b=r}}a}
fn rise(p:P)->f64{let k=RISE.load(std::sync::atomic::Ordering::Relaxed);if k==0||p[2]>75.{return 33.-p[2]}let(x,y)=((p[0]+5.).abs(),p[1].abs());let r=x.hypot(y).max(1.);let(c,s)=(x/r,y/r);let ph=y.atan2(x).to_degrees();
 // the slope is only needed where a finger lies: full up to l past the opening, then level again over 10 mm
 let(cc,f1,side,l)=match k{2=>(-0.02,28.,0.26,7.),_=>(-0.02,28.,0.26,7.)};let sn=(0.342*c-cc).max(side)*ss(0.,f1,ph);let b=sn.asin();let e=r-ropen(c,s)+1.5;let up=if e>3.{e-1.5}else if e>0.{e*e/6.}else{0.};let up=if up<l{up}else{let t=((up-l)/10.).min(1.);l+10.*(t-t*t/2.)};let near=b.tan()*up;// towards chin and nape one even arc across, radius 85 (2) or 110 (3)
 let ar=if k==2{85.}else{110.};let arc=y*y/(2.*ar);let t=ss(36.,56.,x);let lift=near*(1.-t)+arc*t;(33.+lift-p[2])*b.cos()}
fn headonly(p:P)->(f64,u8){let r=map(HO,90.,p);r}const HO:usize=1000;

// finger test at the neck top. World: origin on the nod axis, z up, desk disc top at -74. Neck = turned stem + shoulder round about the nod axis (y). Head = shell with an opening of the same round shape, 2 mm bigger.
type Pf=Vec<(f64,f64)>;
fn b1(v:&Pf,z:f64)->f64{for w in v.windows(2){if z<=w[1].0{let t=((z-w[0].0)/(w[1].0-w[0].0)).clamp(0.,1.);return w[0].1+(w[1].1-w[0].1)*t}}v[v.len()-1].1}
fn se(p:P,a:f64,b:f64,n:f64)->f64{let q=p[0].hypot(p[2]);((q/a).powf(n)+(p[1].abs()/b).powf(n)).powf(1./n)}
fn grad(f:&dyn Fn(P)->f64,p:P)->P{let e=0.05;std::array::from_fn(|i|{let mut a=p;let mut c=p;a[i]+=e;c[i]-=e;(f(a)-f(c))/(2.*e)})}
fn sdse(p:P,a:f64,b:f64,n:f64)->f64{let f=|q:P|se(q,a,b,n)-1.;let g=len(grad(&f,p)).max(1e-4);f(p)/g}
fn smin_(a:f64,b:f64,w:f64)->f64{let h=(0.5+0.5*(b-a)/w).clamp(0.,1.);b+(a-b)*h-w*h*(1.-h)}
fn main(){LV.store(2,std::sync::atomic::Ordering::Relaxed);
 let a:Vec<f64>=std::env::args().skip(1).map(|x|x.parse().unwrap()).collect();RISE.store(a.get(11).cloned().unwrap_or(0.) as usize,std::sync::atomic::Ordering::Relaxed);let(ra,rb,n,kn,ke,lo,hi)=(a[0],a[1],a[2],a[3],a[4],a[5],a[6]);
 let pf:Pf=if a[7]<0.5{vec![(22.,37.5),(24.5,36.6),(27.5,35.1),(33.,31.9),(40.,29.4),(48.,27.7),(56.,26.7),(61.,26.5),(99.,26.5)]}else{vec![(22.,37.5),(24.5,36.6),(27.5,34.9),(33.,31.2),(38.,28.8),(43.,27.4),(49.,26.6),(54.,26.5),(99.,26.5)]};
 let neck=|p:P|{let r=p[0].hypot(p[1]);smin_(r-b1(&pf,p[2]+96.),sdse(p,ra,rb,n),kn).max(-60.)};
 let hs=|p:P|{let q=[p[0]-5.,p[1],p[2]+50.];let f=|q:P|headonly(q).0;let g=len({let e=0.4;let g:P=std::array::from_fn(|i|{let mut a=q;let mut c=q;a[i]+=e;c[i]-=e;(f(a)-f(c))/(2.*e)});g}).max(0.35);{let(u,v)=(f(q)/g,-sdse(p,ra+2.,rb+2.,n));if ke<0.{let r=-ke;(u.max(v)).min(-r)+(u+r).max(0.).hypot((v+r).max(0.))}else{smax(u,v,ke)}}};
 let of=[a[8],a[9],a[10]];let toh=move|w:P,th:f64|{let(s,c)=(th.to_radians().sin(),th.to_radians().cos());[w[0]*c-w[2]*s+of[0],w[1]+of[1],w[2]*c+w[0]*s+of[2]]};

 // where the head presses on a finger lying between head and neck: smallest distance of that point from the nod axis (in the nodding plane), and the lever of the pressing force (its line's distance from the axis). Only where nodding on closes the space.
 let out=std::sync::Mutex::new(vec![]);
 std::thread::scope(|sc|{for t in 0..4{let(out,neck,hs,toh)=(&out,&neck,&hs,&toh);sc.spawn(move||{BK.set(S{b:0.,c:0.,w:0.,n:6.,e:57.});let rho=[4.,6.,8.,10.][t];let mut op=[(999.0f64,0.0f64);13];let mut lv85=[99.0f64;13];let mut best=vec![[(99.0f64,0.0f64,0.0f64);2];13];
  for ti in 0..=13{let th=lo+(hi-lo)*ti as f64/13.;for fi in 0..=12{let ph=AN[fi].to_radians();let(cp,sp)=(ph.cos(),ph.sin());let mut z= -70.;
   while z< -4.{let mut r=60.;for _ in 0..40{r-=neck([r*cp,r*sp,z])*0.9}let p=[r*cp,r*sp,z];let g=grad(&neck,p);let l=len(g);let q:P=std::array::from_fn(|i|p[i]+rho*g[i]/l);
    if hs(toh(q,th))<=rho{let f=|x:P|hs(toh(x,th));let h=grad(&f,q);let hl=len(h);let n:P=std::array::from_fn(|i|h[i]/hl);let c:P=std::array::from_fn(|i|q[i]-rho*n[i]);
      // velocity of the head's point for nodding down: axis y, x forward goes down
      let v=[c[2],0.,-c[0]];let cl=v[0]*n[0]+v[2]*n[2];// along n = towards the finger
      let lev=cl.abs();let dist=c[0].hypot(c[2]);let ang=180.-((0..3).map(|i|n[i]*g[i]/l).sum::<f64>()).clamp(-1.,1.).acos().to_degrees();if ang<op[fi].0{op[fi]=(ang,th)}if ang<85.&&cl.abs()<lv85[fi]{lv85[fi]=cl.abs()}let b=&mut best[fi];if dist<b[0].0{b[0]=(dist,th,lev)}if lev<b[1].0{b[1]=(lev,th,dist)}break}z+=0.25}}}
  let mut o=format!("finger {:>2}:",2.*rho);for fi in 0..=12{let b=best[fi];o+=&format!(" {}:{:.0}/{}",AN[fi],op[fi].0,if lv85[fi]>98.{"-".to_string()}else{format!("{:.1}",lv85[fi])})}out.lock().unwrap().push((t,o))});}});
 let mut r=out.into_inner().unwrap();r.sort();println!("direction from front : smallest opening angle / shortest lever where it is under 85");for x in r{println!("{}",x.1)}
}

const AN:[f64;13]=[0.,10.,15.,20.,25.,30.,37.,45.,180.,165.,160.,155.,150.];