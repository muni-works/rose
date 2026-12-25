// Posts, seam, landings beside the tight spots, for one place of the board. ./kitposts x y z yaw pitch roll, needs field.bin from kitclose and the points file.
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
 
 d=smax(d,33.-p[2],2.5+11.5*ss(22.,46.,p[0])+pk(3,11.*ss(-25.,-55.,p[0]),0.)+pk(2,9.*ss(22.,40.,p[1].abs())*(1.-0.6*ss(22.,46.,p[0])),0.));
 if p[0]< -60.&&BK.get().b>5.&&d.abs()<9.{let(y,z)=(p[1],p[2]-90.);let row=(z/8.).round().clamp(-3.,3.);let hw=(29.5f64*29.5-(row*8.).powi(2)).sqrt()-2.5;let h=(y.abs()-hw).max(0.).hypot(z-row*8.)-2.5;if h<0.15&&d> -6.&&d< -0.4{dark=true}d=smax(d,-(h.max(-d-6.)),0.5);}
 // round side vents: an open ring around a printed disc, 2 x 700 mm2 on the mini
 if !lv(2)&&p[1].abs()>25.{let(x,z)=(p[0]+11.,p[2]-109.);let hole=x.hypot(z)-21.; let hole=hole.abs()-0.45;let o=0;
 let c1=hole.max(if o==0{-d-1.6}else{-d-5.});if o>0&&hole<0.25&&d> -5.4&&-c1>d+0.3{dark=true}d=smax(d,-c1,if o==0{0.4}else{0.8});}
 if lv(2)&&p[1].abs()>25.&&d.abs()<7.{let h=ear(p[0]+14.,p[2]-100.);if h<0.15&&d> -5.&&d< -0.35{dark=true}}
 // seam between face part and back part
 {let q=pk(2,p[0]-17.,p[0]-13.-0.22*(p[2]-91.));let c1=(q.abs()-0.5).max(-d-0.9);}
 // camera, millimetres from the maker's models: lens 14 across, 18.5 long, board 26 x 26, 28 deep over all
 if p[0]>25.{let(y,z)=(p[1].abs(),p[2]-MZ);let _=y;let h=if d.abs()>7.{9.}else{{let k=MK;grille(cc%10,p[1]/k,z/k)*k}};
  if h<0.15&&d> -5.&&d< -0.35{dark=true}}
 let er=(q[1]-e).hypot(p[2]-107.)*sc;let xl=xs(e+7./sc)-0.5/sc;let u=(p[0]-xl)*sc; // er,u in real mm, u=0 lens front
 let dish=pk(5,(er-7.5-0.75*u.max(0.))/1.25,(er-7.7-2.1*u.max(0.))/2.33).max(-u-26.);let d0=d;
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
#[allow(dead_code)]fn main0(){if let Some(l)=std::env::args().nth(4){EAR.store(l.parse().unwrap(),std::sync::atomic::Ordering::Relaxed)}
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
fn se(p:P,a:f64,b:f64,n:f64)->f64{let q=p[0].hypot(p[2]);((q/a).powf(n)+(p[1].abs()/b).powf(n)).powf(1./n)}
fn sdse(p:P,a:f64,b:f64,n:f64)->f64{let f=|q:P|se(q,a,b,n)-1.;let e=0.05;let g:P=std::array::from_fn(|i|{let mut u=p;let mut c=p;u[i]+=e;c[i]-=e;(f(u)-f(c))/(2.*e)});f(p)/len(g).max(1e-4)}
// opening for the neck's shoulder: round about the nod axis (x -5, z 50), 2 mm bigger than the shoulder (41 x 31, exponent 2.5)
fn headonly(p:P)->(f64,u8){let mut r=map(HO,90.,p);if std::env::args().nth(5).is_some()&&p[2]<98.{r.0=smax(r.0,-0.7*sdse([p[0]+5.,p[1],p[2]-50.],43.,33.,2.5),2.)}r}const HO:usize=1000;
// ---- NVIDIA's real kit (board, cooler, fan, sockets, cards under it; no tray, no aerials) in the real head, any tilt. Largest possible smallest gap to everything.
use std::sync::atomic::*;
const X0:P=[-80.,-58.,28.];const NG:[usize;3]=[135,117,130];
fn gi(i:usize,j:usize,k:usize)->usize{(i*NG[1]+j)*NG[2]+k}
struct F{d:Vec<f32>}
impl F{fn at(&self,p:P)->f64{let mut u=[0usize;3];let mut t=[0f64;3];for a in 0..3{let v=(p[a]-X0[a]).clamp(0.,NG[a] as f64-1.001);u[a]=v as usize;t[a]=v-u[a] as f64}let mut s=0.;for c in 0..8{let(i,j,k)=(c&1,c>>1&1,c>>2);let w=(if i==1{t[0]}else{1.-t[0]})*(if j==1{t[1]}else{1.-t[1]})*(if k==1{t[2]}else{1.-t[2]});s+=w*self.d[gi(u[0]+i,u[1]+j,u[2]+k)] as f64}
  let o=(0..3).map(|a|(X0[a]-p[a]).max(p[a]-X0[a]-NG[a] as f64+1.).max(0.)).sum::<f64>();s-o}}
fn field(){ // distance to the head's outside, plus inside
 let st=||{BK.set(S{b:0.,c:0.,w:0.,n:6.,e:57.})};LV.store(5,Ordering::Relaxed);st();let h=1.0;let m:[usize;3]=[150,124,134];let o:P=[-86.,-62.,25.];
 let val:Vec<f32>=std::thread::scope(|s|{let hs:Vec<_>=(0..6).map(|q|s.spawn(move||{st();let mut v=vec![];for i in (q..m[0]).step_by(6){let mut r=Vec::with_capacity(m[1]*m[2]);for j in 0..m[1]{for k in 0..m[2]{r.push(map(HO,90.,[o[0]+i as f64*h,o[1]+j as f64*h,o[2]+k as f64*h]).0 as f32)}}v.push((i,r))}v})).collect();let mut all=vec![vec![];m[0]];for h in hs{for(i,r)in h.join().unwrap(){all[i]=r}}all.concat()});
 let id=|i:usize,j:usize,k:usize|(i*m[1]+j)*m[2]+k;let mut sp:Vec<P>=vec![];for i in 0..m[0]-1{for j in 0..m[1]-1{for k in 0..m[2]-1{let a=val[id(i,j,k)] as f64;for(e,b)in[val[id(i+1,j,k)],val[id(i,j+1,k)],val[id(i,j,k+1)]].iter().enumerate(){let b=*b as f64;if a*b<0.{let mut lo=0.;let mut hi=1.;let base=[o[0]+i as f64,o[1]+j as f64,o[2]+k as f64];let f=|t:f64|{let mut p=base;p[e]+=t;map(HO,90.,p).0};for _ in 0..9{let mid=(lo+hi)/2.;if f(mid)*a>0.{lo=mid}else{hi=mid}}let mut p=base;p[e]+=(lo+hi)/2.;sp.push(p)}}}}}
 // nearest surface point by buckets of 4
 let key=|p:P|((p[0]/4.).floor() as i64,(p[1]/4.).floor() as i64,(p[2]/4.).floor() as i64);let mut g=std::collections::HashMap::<(i64,i64,i64),Vec<P>>::new();for p in &sp{g.entry(key(*p)).or_default().push(*p)}
 let d:Vec<Vec<f32>>=std::thread::scope(|s|{let g=&g;let hs:Vec<_>=(0..6).map(|q|s.spawn(move||{st();let mut v=vec![];for i in (q..NG[0]).step_by(6){let mut r=vec![];for j in 0..NG[1]{for k in 0..NG[2]{let p=[X0[0]+i as f64,X0[1]+j as f64,X0[2]+k as f64];let c=key(p);let mut b=1e9f64;let mut n=0i64;while n<=16{for x in -n..=n{for y in -n..=n{let zs:Vec<i64>=if x.abs()==n||y.abs()==n{(-n..=n).collect()}else{vec![-n,n]};for z in zs{if let Some(l)=g.get(&(c.0+x,c.1+y,c.2+z)){for q in l{let e=(p[0]-q[0]).powi(2)+(p[1]-q[1]).powi(2)+(p[2]-q[2]).powi(2);if e<b{b=e}}}}}}if b.sqrt()<=n as f64*4.{break}n+=1}
   let s=if map(HO,90.,p).0<0.{1.}else{-1.};r.push((s*b.sqrt()) as f32)}}v.push((i,r))}v})).collect();let mut all=vec![vec![];NG[0]];for h in hs{for(i,r)in h.join().unwrap(){all[i]=r}}all});
 let b:Vec<u8>=d.concat().iter().flat_map(|x|x.to_le_bytes()).collect();std::fs::write("field.bin",b).unwrap();let mut l=[9e9;3];let mut u=[-9e9;3];for p in &sp{for k in 0..3{l[k]=f64::min(l[k],p[k]);u[k]=f64::max(u[k],p[k])}}println!("{} surface points, head {l:.1?} .. {u:.1?}",sp.len())}
// distance to the neck's parts, negative inside. Motor 46 across with a 1.2 holder, 44 long, arm and bearing beside it; shoulder sweeps 41 round the axis, its edge comes up 17 degrees over level when the head leans
fn neck(p:P)->f64{let(x,z)=(p[0]+5.,p[2]-50.);let r=x.hypot(z);let y=p[1].abs();let q=[(r-24.2).max(0.),(y-29.).max(0.)];let motor=if r<24.2&&y<29.{(r-24.2).max(y-29.)}else{q[0].hypot(q[1])};
 let k=((r/41.).powf(2.5)+(y/31.).powf(2.5)).powf(0.4);let sh=(k-1.)*r.hypot(y)/k.max(0.3);let a=z.atan2(x.abs()).to_degrees();let up=if a>17.{r*(a-17.).to_radians().min(1.57).sin()}else{-1e9};let arm=boxd([p[0],y,p[2]],[-15.,29.,40.],[5.,44.,60.]);let spk=boxd([p[0],y,p[2]],[37.,0.,53.],[46.,20.,73.]);motor.min(sh.max(up)).min(arm).min(spk)}
// Pi v2 cameras: board 25 x 24 x 1, sensor and lens in front, plug behind: 9 deep in all, lens front at the shell's
fn boxd(p:P,l:P,h:P)->f64{let d:P=std::array::from_fn(|k|(l[k]-p[k]).max(p[k]-h[k]));len([d[0].max(0.),d[1].max(0.),d[2].max(0.)])+d[0].max(d[1]).max(d[2]).min(0.)}
fn cams(p:P)->f64{let q=[p[0],p[1].abs(),p[2]];boxd(q,[31.,12.5,94.5],[40.,37.5,119.5])}

fn edt(o:&Vec<bool>)->Vec<f32>{let mut d:Vec<f32>=o.iter().map(|b|if *b{0.}else{1e6}).collect();let[a,b,c]=NG;for ax in 0..3{let(n,m1,m2)=match ax{0=>(a,b,c),1=>(b,a,c),_=>(c,a,b)};let id=|t:usize,u:usize,v:usize|match ax{0=>gi(t,u,v),1=>gi(u,t,v),_=>gi(u,v,t)};for u in 0..m1{for v in 0..m2{let l:Vec<f32>=(0..n).map(|t|d[id(t,u,v)]).collect();if l.iter().all(|x|*x>=1e6){continue}for t in 0..n{let mut m=1e6f32;for q in 0..n{if l[q]<m{let e=l[q]+(q as f32-t as f32).powi(2);if e<m{m=e}}}d[id(t,u,v)]=m}}}}d.iter().map(|x|x.sqrt()).collect()}
fn neck2(p:P)->f64{let(x,z)=(p[0]+5.,p[2]-50.);let r=x.hypot(z);let y=p[1].abs();let q=[(r-24.2).max(0.),(y-29.).max(0.)];let motor=if r<24.2&&y<29.{(r-24.2).max(y-29.)}else{q[0].hypot(q[1])};let k=((r/41.).powf(2.5)+(y/31.).powf(2.5)).powf(0.4);let sh=(k-1.)*r.hypot(y)/k.max(0.3);let a=z.atan2(x.abs()).to_degrees();let up=if a>17.{r*(a-17.).to_radians().min(1.57).sin()}else{-1e9};let spk=boxd([p[0],y,p[2]],[37.,0.,53.],[46.,20.,73.]);motor.min(sh.max(up)).min(spk)}
fn main(){let f=F{d:std::fs::read("field.bin").unwrap().chunks(4).map(|c|f32::from_le_bytes(c.try_into().unwrap())).collect()};
let q:Vec<f64>=std::env::args().skip(1).map(|x|x.parse().unwrap()).collect();let(sa,ca)=q[3].sin_cos();let(sb,cb)=q[4].sin_cos();let(sc,cc)=q[5].sin_cos();let m=[[ca*cb,ca*sb*sc-sa*cc,ca*sb*cc+sa*sc],[sa*cb,sa*sb*sc+ca*cc,sa*sb*cc-ca*sc],[-sb,cb*sc,cb*cc]];
let put=|p:P|->P{let p=[p[0]-46.,p[1]-22.5,p[2]-12.];std::array::from_fn(|i|q[i]+m[i][0]*p[0]+m[i][1]*p[1]+m[i][2]*p[2])};
// kit as filled columns across the board, 1.5 cells, air over the fan included
let mut col=std::collections::HashMap::<(i64,i64),(f64,f64)>::new();for l in std::fs::read_to_string("Rh.txt").unwrap().lines(){let v:Vec<f64>=l.split(' ').map(|x|x.parse().unwrap()).collect();let e=col.entry(((v[0]/1.5).round() as i64,(v[1]/1.5).round() as i64)).or_insert((9e9,-9e9));e.0=e.0.min(v[2]);e.1=e.1.max(v[2])}
let mut oc=vec![false;NG[0]*NG[1]*NG[2]];for((x,y),(l,h))in &col{for ix in 0..3{for iy in 0..3{let mut z=*l;loop{let w=put([*x as f64*1.5+(ix as f64-1.)*0.5,*y as f64*1.5+(iy as f64-1.)*0.5,z]);let g:[i64;3]=std::array::from_fn(|k|(w[k]-X0[k]).round() as i64);if (0..3).all(|k|g[k]>=0&&g[k]<NG[k] as i64){oc[gi(g[0] as usize,g[1] as usize,g[2] as usize)]=true}if z>=*h{break}z=(z+0.5).min(*h)}}}}
let kit=F{d:edt(&oc)};println!("holes for the posts, on the board (x,y) -> in the head, free straight down from the board to the neck or shell:");for h in [[0.,0.],[86.,0.],[0.,58.],[86.,58.]]{let mut t=0.;let mut p=[0.;3];while t<70.{p=put([h[0],h[1],-t]);if neck(p)<0.||f.at(p)<2.5{break}t+=0.5}println!("  {:?} -> {:.3?}, {t:.1} free, ends at {:.0?}",h,put([h[0],h[1],0.]),p)}

let clr=|p:P,sh:f64|{(f.at(p)-sh).min(neck2(p)).min(cams(p)).min(kit.at(p))};

// shell while its halves slide on along x to the seam at 17: the tightest place between p and the seam. mode 0: only closed
let slide=|p:P|{let mut m=9e9f64;let(a,b)=if p[0]<17.{(p[0],17.)}else{(17.,p[0])};let mut x=a;while x<=b{m=m.min(f.at([x,p[1],p[2]]));x+=1.}m.min(f.at(p))};
let free=|p:P|{(slide(p)-2.5).min(neck2(p)).min(cams(p)).min(kit.at(p))};
let bars:Vec<(&str,Vec<P>)>=vec![("L front post",vec![put([0.,0.,-7.]),[-14.,37.,72.579],[-14.,37.,58.]]),("L rear post",vec![put([86.,0.,-7.]),[-36.134,37.,61.21],[-14.,37.,58.]]),("R front post",vec![put([0.,58.,-7.]),[-9.,-39.012,70.994],[-9.,-34.,58.]]),("R rear post",vec![put([86.,58.,-7.]),[-36.369,-37.,57.619],[-14.,-37.,58.]])];
let samp=|v:&Vec<P>|{let mut o=vec![];for w in v.windows(2){let l=len(add(w[1],w[0],-1.));let n=(l).ceil() as usize;for j in 0..=n{o.push(std::array::from_fn::<f64,3,_>(|c|w[0][c]+(w[1][c]-w[0][c])*j as f64/n as f64))}}o};
for(n,v)in &bars{let s=samp(v);let(mut a,mut b,mut pa,mut pb)=(9e9,9e9,[0.;3],[0.;3]);for p in &s{let d=len(add(*p,v[0],-1.));let e=len(add(*p,v[v.len()-1],-1.));if d>5.&&e>4.{let c=clr(*p,2.5)-4.;if c<a{a=c;pa=*p}let c=slide(*p)-6.5;if c<b{b=c;pb=*p}}}println!("{n}: spare closed {a:.2} at {pa:.0?}, shell while sliding {b:.2} at {pb:.0?}")}
for file in ["n/z/left.stl","n/z/right.stl"]{let b=std::fs::read(file).unwrap();let n=(b.len()-84)/50;let mut w=[(9e9f64,[0.;3]);5];let tops=[put([0.,0.,0.]),put([86.,0.,0.]),put([0.,58.,0.]),put([86.,58.,0.])];let ends=[[-14.,37.,56.5],[-9.,-34.,56.5],[-14.,-37.,56.5]];
 for t in 0..n{let v:Vec<P>=(0..3).map(|q|std::array::from_fn(|k|{let o=84+50*t+12+12*q+4*k;f32::from_le_bytes(b[o..o+4].try_into().unwrap()) as f64})).collect();let l=(0..3).map(|q|len(add(v[q],v[(q+1)%3],-1.))).fold(0.,f64::max);let m=(l/0.7).ceil().max(1.) as usize;for a in 0..=m{for c in 0..=m-a{let(x,y)=(a as f64/m as f64,c as f64/m as f64);let p:P=std::array::from_fn(|k|v[0][k]+(v[1][k]-v[0][k])*x+(v[2][k]-v[0][k])*y);
  let top=tops.iter().any(|t|len(add(*t,p,-1.))<9.);let end=ends.iter().any(|t|len(add(*t,p,-1.))<7.);
  for(k,d)in[f.at(p)-2.5,slide(p)-2.5,cams(p),if tops.iter().any(|t|{let q=add(*t,p,-1.);let ax=add(put([0.,0.,1.]),put([0.,0.,0.]),-1.);let h=dot(q,ax);len(add(q,ax,-h))<4.6&&h.abs()<9.}){9e9}else{kit.at(p)},if end{9e9}else{neck2(p)}].into_iter().enumerate(){if d<w[k].0{w[k]=(d,p)}}}}}
 println!("FIT {file}");for(n,q)in["to the 2.5 wall, closed","to the 2.5 wall while sliding on","to the cameras","to the board and its parts, post tops left out","to the neck, arm ends left out"].iter().zip(w){println!("FIT   {n}: {:.2} at {:.0?}",q.0,q.1)}}
 // everything together: plug holder, small boxes, cable ways
 let inv=|p:P|->P{let d=[p[0]-q[0],p[1]-q[1],p[2]-q[2]];let c=[46.,22.5,12.];std::array::from_fn(|k|c[k]+(0..3).map(|i|m[i][k]*d[i]).sum::<f64>())};
 let hold=|p:P|{let b=inv(p);let e:P=std::array::from_fn(|k|(b[k]-[30.,-22.,7.][k]).abs()-[32.,3.,4.][k]);let o=e.iter().map(|v|v.max(0.).powi(2)).sum::<f64>().sqrt();o+e.iter().fold(-9e9f64,|a,b|a.max(*b)).min(0.)};
 let mut fo=vec![false;NG[0]*NG[1]*NG[2]];let mut hw=(9e9f64,[0.;3]);
 for file in ["n/z/left.stl","n/z/right.stl"]{let b=std::fs::read(file).unwrap();for t in 0..(b.len()-84)/50{let v:Vec<P>=(0..3).map(|q|std::array::from_fn(|k|{let o=84+50*t+12+12*q+4*k;f32::from_le_bytes(b[o..o+4].try_into().unwrap()) as f64})).collect();let l=(0..3).map(|q|len(add(v[q],v[(q+1)%3],-1.))).fold(0.,f64::max);let n=(l/0.5).ceil().max(1.) as usize;for a in 0..=n{for c in 0..=n-a{let(x,y)=(a as f64/n as f64,c as f64/n as f64);let p:P=std::array::from_fn(|k|v[0][k]+(v[1][k]-v[0][k])*x+(v[2][k]-v[0][k])*y);let h=hold(p);if h<hw.0{hw=(h,p)}let g:[i64;3]=std::array::from_fn(|k|(p[k]-X0[k]).round() as i64);if (0..3).all(|k|g[k]>=0&&g[k]<NG[k] as i64){fo[gi(g[0] as usize,g[1] as usize,g[2] as usize)]=true}}}}}
 println!("ALL frame to the plug holder {:.2} at {:.0?}",hw.0,hw.1);let fr=F{d:edt(&fo)};
 let base=|p:P|(slide(p)-2.5).min(neck2(p)).min(cams(p)).min(kit.at(p)).min(hold(p)).min(fr.at(p)-0.5);
 let mut placed:Vec<(P,[P;3],P)>=vec![];let bx=|p:P,b:&(P,[P;3],P)|{let d=add(p,b.0,-1.);let e:P=std::array::from_fn(|k|dot(d,b.1[k]).abs()-b.2[k]);let o=e.iter().map(|v|v.max(0.).powi(2)).sum::<f64>().sqrt();o+e.iter().fold(-9e9f64,|a,b|a.max(*b)).min(0.)};
 let mut sd=88172645463325252u64;let mut rnd=||{sd^=sd<<13;sd^=sd>>7;sd^=sd<<17;(sd>>11) as f64/(1u64<<53) as f64*2.-1.};
 for(name,c0,h)in[("CAN adapter",[-31.,15.,121.],[30.,12.5,6.]),("speaker",[30.,0.,62.],[4.5,20.,10.]),("sound",[17.,16.,81.],[20.,9.,4.5]),("microphone left",[-7.,37.,84.],[7.5,6.,2.]),("microphone right",[-10.,-46.,90.],[7.5,6.,2.])]{
  let score=|c:P,r:&[P;3]|{let n:[i32;3]=std::array::from_fn(|k|(2.*h[k]/2.5f64).ceil() as i32);let mut w=9e9f64;for a in 0..=n[0]{for b in 0..=n[1]{for d in 0..=n[2]{let t=[a as f64/n[0] as f64*2.-1.,b as f64/n[1] as f64*2.-1.,d as f64/n[2] as f64*2.-1.];let p:P=std::array::from_fn(|k|c[k]+(0..3).map(|i|r[i][k]*t[i]*h[i]).sum::<f64>());let v=placed.iter().fold(base(p),|a,b|a.min(bx(p,b)));w=w.min(v);if w< -12.{return w}}}}w};
  let rot=|r:&[P;3],w:P|->[P;3]{let a=len(w).max(1e-9);let u=[w[0]/a,w[1]/a,w[2]/a];std::array::from_fn(|i|{let v=r[i];let x=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];let d=dot(u,v);std::array::from_fn(|k|v[k]*a.cos()+x[k]*a.sin()+u[k]*d*(1.-a.cos()))})};
  let ax=[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]];let bax:[P;3]=std::array::from_fn(|k|[m[0][k],m[1][k],m[2][k]]);let mut best=(-9e9,c0,ax);
  for st in 0..12{let b=if st<6{ax}else{bax};let pm=[[0,1,2],[1,0,2],[0,2,1],[2,1,0],[1,2,0],[2,0,1]][st%6];let mut cur=(0.,c0,[b[pm[0]],b[pm[1]],b[pm[2]]]);cur.0=score(cur.1,&cur.2);for it in 0..500{let z=1.-it as f64/520.;let c:P=std::array::from_fn(|k|cur.1[k]+rnd()*5.*z);if len(add(c,c0,-1.))>14.{continue}let r=rot(&cur.2,[rnd()*0.4*z,rnd()*0.4*z,rnd()*0.4*z]);let v=score(c,&r);if v>cur.0{cur=(v,c,r)}}if cur.0>best.0{best=cur}}
  println!("ALL {name}: spare {:.2}, middle {:.1?}, long side {:.2?}, short side {:.2?}",best.0,best.1,best.2[0],best.2[2]);placed.push((best.1,best.2,h))}
 // widest way for a cable
 let al=|p:P|placed.iter().fold(base(p),|a,b|a.min(bx(p,b)));let c:Vec<f64>=(0..NG[0]*NG[1]*NG[2]).map(|q|al([X0[0]+(q/(NG[1]*NG[2])) as f64,X0[1]+(q/NG[2]%NG[1]) as f64,X0[2]+(q%NG[2]) as f64])).collect();
 let start=|p:P|{let mut b=(9e9,0,p);for i in 0..NG[0]{for j in 0..NG[1]{for k in 0..NG[2]{let w=[X0[0]+i as f64,X0[1]+j as f64,X0[2]+k as f64];let d=len(add(w,p,-1.));if d<7.&&-c[gi(i,j,k)]+d*0.1<b.0{b=(-c[gi(i,j,k)]+d*0.1,gi(i,j,k),w)}}}}(b.1,b.2)};
 let ad=placed[0];let endp=|s:f64|->P{std::array::from_fn(|k|ad.0[k]+ad.1[0][k]*s*34.)};
 for(n,from,to)in[("USB plugs to the adapter, end 1",put([45.,-29.,7.]),endp(1.)),("USB plugs to the adapter, end 2",put([45.,-29.,7.]),endp(-1.)),("power plug to the neck, left",put([4.,-29.,7.]),[-5.,30.,66.]),("power plug to the neck, left",put([4.,-29.,7.]),[-5.,31.,66.]),("adapter end 1 to the neck, left",endp(1.),[-5.,31.,66.]),("adapter end 2 to the neck, left",endp(-1.),[-5.,31.,66.])]{let(a,pa)=start(from);let(b,pb)=start(to);let mut w=vec![-9e9f64;c.len()];w[a]=c[a];let mut h=std::collections::BinaryHeap::new();h.push(((c[a]*1000.) as i64,a));while let Some((d,q))=h.pop(){if q==b{break}if (d as f64)/1000.<w[q]-0.002{continue}let g=[q/(NG[1]*NG[2]),q/NG[2]%NG[1],q%NG[2]];for(dx,dy,dz)in[(1i64,0i64,0i64),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{let n=[g[0] as i64+dx,g[1] as i64+dy,g[2] as i64+dz];if (0..3).any(|k|n[k]<0||n[k]>=NG[k] as i64){continue}let i=gi(n[0] as usize,n[1] as usize,n[2] as usize);let v=w[q].min(c[i]);if v>w[i]{w[i]=v;h.push(((v*1000.) as i64,i))}}}println!("ALL cable {n}: round {:.1} passes, from {pa:.0?} to {pb:.0?}",2.*w[b])}
}
fn pos0(f:&dyn Fn([usize;3])->P,q:usize)->P{f([q/(NG[1]*NG[2]),q/NG[2]%NG[1],q%NG[2]])}
