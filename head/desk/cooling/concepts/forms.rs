// Every opening is a step: one skin ends over the next and the air goes through under its edge. s = how far below the edge.
fn step(s:f64,depth:f64,fade:f64)->f64{if s<=0.{0.}else{depth*(s/1.6).min(1.)*(-(s-1.6).max(0.)/fade).exp()}}
fn ss(a:f64,b:f64,x:f64)->f64{let t=((x-a)/(b-a)).clamp(0.,1.);t*t*(3.-2.*t)}
fn seg2(p:[f64;2],a:[f64;2],b:[f64;2],ra:f64,rb:f64)->f64{let(pa,ba)=([p[0]-a[0],p[1]-a[1]],[b[0]-a[0],b[1]-a[1]]);let h=((pa[0]*ba[0]+pa[1]*ba[1])/(ba[0]*ba[0]+ba[1]*ba[1])).clamp(0.,1.);(pa[0]-h*ba[0]).hypot(pa[1]-h*ba[1])-(ra+(rb-ra)*h)}
// Flap over one end of the cell tunnel: flush at its front edge (hinge), standing proud at the back, so gas can only push it open backwards.
// returns (how much the skin is raised, dark under the edge). l: outline in side view, negative inside
fn flap(l:f64,t:f64,raise:f64)->(f64,bool){let k=ss(0.10,0.95,t);(if l<0.{raise*k*(1.-0.35*(-(l/3.0).powi(2)).exp())}else{-1.6*k*(-l/7.).exp()},l>0.&&l<1.3&&t>0.22)}
fn fin2(x:f64,z:f64)->(f64,f64){let u=[-0.990,-0.139];let w=[x-20.,z-118.];let a=w[0]*u[0]+w[1]*u[1];let b=-w[0]*u[1]+w[1]*u[0];let b= -b;let t=(a/66.).clamp(0.02,0.98);let b=b+4.*t*t;let rad=22.5*(3.1416*t.powf(0.72)).sin().max(0.).powf(0.62);((a-t*66.).hypot(b)-rad,t)}
fn feather2(x:f64,z:f64)->(f64,f64){let t=((14.-x)/62.).clamp(0.,1.);let l=((x+15.)/31.).abs().powf(2.5)+((z-115.-0.10*(x+15.))/26.).abs().powf(2.5);((l.powf(0.4)-1.)*25.,t)}
pub fn opening(c:usize)->f64{let mut n=0;for i in -160..80{for j in 120..320{let(x,z)=(i as f64*0.5,j as f64*0.5);let l=if c==1{fin2(x,z).0}else{feather2(x,z).0};if l< -4.{n+=1}}}n as f64*0.25/100.}
// skin(c,p): distance and whether this spot lies in the dark under an edge
fn skin(c:usize,p:P,_g:&Grid)->(f64,bool){let q=[p[0],p[1].abs(),p[2]];match c{
 1=>{let mut d=ell(p,[-14.5,0.,99.],[65.,56.,57.5]);d=smin(d,ell(p,[4.,0.,76.],[47.,46.,36.]),34.);d=smin(d,ell(p,[-12.5,0.,54.],[58.5,50.,43.]),30.);
  let th=p[1].atan2(p[0]+4.);let a=th.abs();
  // calm mouth line, rises towards its ends
  let zl=64.5+7.5*(a/1.2).powi(2);let ml=(-((p[2]-zl)/1.0).powi(2)).exp()*2.4*(1.-ss(1.05,1.3,a));d+=ml;
  // throat grooves run from the chin backwards, as on a real whale; each is an edge and air slips in under it
  let mut dark=false;for k in 0..2{let e=zl-9.5-9.5*k as f64+(k as f64)*1.5*(a/1.2).powi(2);let end=1.72-0.14*k as f64;let win=1.-ss(end-0.40,end,a);let s=e-p[2];if s>0.{d+=step(s,4.2,4.6)*win*(-(s/9.).powi(4)).exp();dark|=s<2.3&&win>0.5}}
  // blowhole behind the crown: the front skin runs out over the back
  if p[0]< -20.{let on=1.-ss(-42.,-20.,p[0]);let e=139.-0.0085*p[1]*p[1];let win=on*(1.-ss(26.,42.,q[1]));let s=e-p[2];let r=step(s,8.0,13.)*win;d+=r-1.6*(-(s.max(-60.)/11.).powi(2)).exp()*win*if s<0.{1.}else{0.};dark|=s>0.&&s<1.2+4.5*win&&win>0.25}
  if q[1]>24.{let(l,t)=fin2(p[0],p[2]);if l<16.{let(h,k)=flap(l,t,3.2);d-=h*ss(25.,36.,q[1])*(1.-ss(8.,16.,l));dark|=k}}
  (d,dark)}
 2=>{let mut d=ell(p,[-15.,0.,97.],[63.,57.5,59.5]);d=smin(d,ell(p,[-10.,0.,56.],[60.,54.,46.]),30.);let mut dark=false;
  // heart-shaped face disc, two shallow bowls round the eyes meet in a ridge
  if p[0]>-6.{let sy=(p[1]*p[1]+12.).sqrt();let rad=seg2([sy,p[2]],[17.,91.],[3.,71.],25.5,18.5);let on=ss(-6.,8.,p[0]);let s=rad;let r=step(s,5.0,16.);d+=r*on;dark|=s>0.2&&s<2.6&&p[0]>2.;
   let de=(q[1]-22.).hypot(p[2]-88.);let bowl=5.5*(-(de/15.5).powi(2)).exp();let rim=2.0*(-((rad+3.)/4.).powi(2)).exp()*if s<0.{1.}else{0.};d+=(bowl-rim)*on;
   d-=2.0*(-(p[1]/5.0).powi(2)).exp()*(-((p[2]-79.)/11.).powi(2)).exp()*on}
  // rows of broad feathers down the back
  if p[0]<4.{let ph=p[1].atan2(-(p[0]+8.));let fade=(1.-ss(0.95,1.4,ph.abs()))*ss(3.,12.,feather2(p[0],p[2]).0);for k in 0..3{let n=0.80;let u=((ph/n+if k%2==0{0.5}else{0.}).rem_euclid(1.)-0.5)*2.;let e=134.-26.*k as f64-7.0*(1.-u*u*0.94).sqrt()+2.;let s=e-p[2];if s>0.&&s<27.{d+=step(s,5.0,9.0)*fade*(1.-ss(14.,26.,s));dark|=s<2.2&&fade>0.5}}}
  if q[1]>24.{let(l,t)=feather2(p[0],p[2]);if l<16.{let(h,k)=flap(l,t,3.4);d-=h*ss(25.,36.,q[1])*(1.-ss(8.,16.,l));dark|=k}}
  (d,dark)}
 3=>{let mut d=ell(p,[-19.,0.,97.],[60.,55.,57.]);d=smin(d,ell(p,[-11.,0.,55.],[60.,54.,45.]),30.);d=smin(d,cap(p,[6.,0.,80.],[37.,0.,68.],33.,17.),26.);let mut dark=false;
  // cheekbone: runs from the muzzle up to the root of the ear, hollow cheek under it
  let a=q[1].atan2(p[0]+10.);let e=62.+21.*ss(0.35,1.9,a);let win=ss(0.62,1.0,a)*(1.-ss(1.75,2.25,a));let s=e-p[2];d-=1.2*(-((s+4.)/10.).powi(2)).exp()*ss(0.25,0.7,a)*(1.-ss(1.9,2.6,a));d+=step(s,6.5,15.)*win;dark|=s>0.&&s<4.2&&win>0.4;
  // brow: one calm ridge over the eye that runs into the root of the ear
  let br=cap([p[0],(p[1]*p[1]+60.).sqrt(),p[2]],[37.,17.,107.],[6.,42.,110.],3.,8.);d=smin(d,br,24.);
  let ear=earf(q,0.,0.);let und=ell(q,[-44.,37.,112.],[25.,9.,7.]);let head=smax(d,-und,3.);dark|=und<0.8&&p[0]< -22.&&ear>0.5;let k=3.+13.*ss(-34.,2.,p[0]);(smin(head,ear,k),dark)}
 _=>(9e9,false)}}
// long ear laid back: a leaf along u, flat across n. off moves it outwards, thin makes it smaller (for the hollow)
fn earf(q:P,off:f64,thin:f64)->f64{let r=[13.,38.,112.];let u=norm([-80.,3.,26.]);let n0=norm([-0.16,0.93,0.32]);let h=dot(n0,u);let n=norm(add(n0,u,-h));let v=[n[1]*u[2]-n[2]*u[1],n[2]*u[0]-n[0]*u[2],n[0]*u[1]-n[1]*u[0]];let w=sub(q,r);let e=[dot(w,u),dot(w,v),(dot(w,n)-off+5.*((dot(w,u)-40.)/45.).powi(2))*1.9];let t=(e[0]/86.).clamp(0.04,0.97);let rad=(19.0*(3.1416*t.powf(0.80)).sin().max(0.).powf(0.72)+1.2-thin).max(0.3);(len([e[0]-t*86.,e[1],e[2]])-rad)/1.9}
fn earcup(p:P)->f64{earf([p[0],p[1].abs(),p[2]],8.6,3.2)}
static NX:std::sync::OnceLock<f64>=std::sync::OnceLock::new();
static EYES:std::sync::OnceLock<Vec<(f64,P)>>=std::sync::OnceLock::new();
fn eyes(g:&Grid)->&'static Vec<(f64,P)>{EYES.get_or_init(||(0..4).map(|c|{if c==3{let mut x=85.;while skin(3,[x,0.,75.],g).0>0.02{x-=0.05}let _=NX.set(x);}if c==0{let mut x=80.;while g.at([x,22.,88.])>0.02{x-=0.05}eprintln!("form today: skin in front of the camera at x {x:.1}");return(0.,[1.,0.,0.])}let f=|p:P|skin(c,p,g).0;let mut x=85.;while f([x,22.,88.])>0.02{x-=0.05}let p=[x,22.,88.];let n=norm(std::array::from_fn(|k|{let mut a=p;let mut b=p;a[k]+=3.;b[k]-=3.;f(a)-f(b)}));eprintln!("form {c}: eye on the skin at x {x:.1}, looks {:.0} deg outwards, {:.0} up",n[1].atan2(n[0]).to_degrees(),n[2].asin().to_degrees());(x,n)}).collect())}
fn form(c:usize,p:P,g:&Grid)->(f64,u8){let q=[p[0],p[1].abs(),p[2]];let floor=33.-p[2];let mut b=(9e9f64,0u8);if c==0{let d=smax(g.at(p)*0.85,floor,2.);let pill={let r=[(q[1]-22.)/8.1,(p[2]-88.)/9.7];r[0].hypot(r[1])-1.};let seat=(pill*7.).max(12.-p[0]);let d=smax(d,-(seat.max(-(d+1.2))),0.4);put(&mut b,d,0);
  put(&mut b,((q[1]-22.).hypot(p[2]-88.)-4.7).max(15.-p[0]).max(g.at(p)*0.85+0.9),1);
  let mut dots=9e9f64;for i in 0..5{let y=i as f64*4.6;let z=60.+0.045*y*y;dots=dots.min((q[1]-y).hypot(p[2]-z)-1.1)}for i in -3..=3i32{for j in -3..=3i32{let(x,z)=(-14.+i as f64*4.2+if j&1!=0{2.1}else{0.},90.+j as f64*3.7);if (x+14.).hypot(z-90.)<12.&&q[1]>30.{dots=dots.min((p[0]-x).hypot(p[2]-z)-0.95)}}}let w=if q[1]>30.{0.}else{15.-p[0]};put(&mut b,dots.max(w).max(g.at(p)*0.85-0.12),2);return b}
 let(d,dark)=skin(c,p,g);let mut d=d*if c==2{0.42}else{0.6};let mut m=if dark{2}else{0};if c==3{let e=earcup(p);if -e*0.8+0.9>d{m=3}d=smax(d,-e*0.8,1.2)}
 let(ex,n)=eyes(g)[c];let(ra,rb,out)=match c{1=>(8.6,8.6,1.6),2=>(12.,12.,2.8),_=>(8.4,9.6,1.8)};let w=sub(q,[ex,22.,88.]);let along=dot(w,n);let mut t=norm([-n[1],n[0],0.]);if c==3{t=norm([t[0],t[1],-0.04])}let tu=dot(w,t);let v=add(add(w,n,-along),t,-tu);let vv=dot(v,norm(sub([0.,0.,1.],[n[0]*n[2],n[1]*n[2],n[2]*n[2]])));let e=ell([along-out+5.,tu,vv],[0.;3],[5.,rb,ra]);
 // soft lid round the eye
 let lid=((tu/(rb+1.)).hypot(vv/(ra+1.))-1.)*8.;let d=d+0.5*(1.-(lid.abs()/1.6)).max(0.)*if along.abs()<14.{1.}else{0.};put(&mut b,smax(d,floor*0.62,1.5),m);put(&mut b,e*0.8,1);
 if c==3{let nx=ell(p,[NX.get().copied().unwrap_or(55.)-1.2,0.,75.],[3.6,5.6,3.6]);put(&mut b,nx,2)}b}
fn inside(g:&Grid){for c in 1..3{println!("form {c}: opening under the flap {:.1} cm2 per side",opening(c))}{let mut n=0;let u=norm([-80.,3.,26.]);let n0=norm([-0.16,0.93,0.32]);let h=dot(n0,u);let m=norm(add(n0,u,-h));let v=cr(m,u);for i in 0..180{for j in -60..60{let p=add(add(add([13.,38.,112.],u,i as f64*0.5),v,j as f64*0.5),m,5.5);if earcup(p)<0.{n+=1}}}println!("form 3: opening of the ear {:.1} cm2 per side",n as f64*0.25/100.)}// what has to fit: board, heatsink with fan, second board, motor cage (plain boxes, their corners)
 let bx:[(&str,P,P);10]=[("two lower cells",[-31.,-37.,97.],[10.,37.,117.]),("upper cell",[-15.,-35.,117.],[-6.,35.,135.5]),("board",[-35.2,-28.,46.5],[-33.6,28.,131.5]),("module",[-45.,-25.,54.],[-35.2,25.,124.]),("heatsink",[-55.,-20.,60.5],[-45.,20.,117.5]),("fan",[-64.,-25.,62.],[-54.,25.,112.]),("second board",[12.,-22.5,94.5],[21.,22.5,124.5]),("motor",[-16.2,-20.2,41.4],[24.2,20.2,93.5]),("plugs",[-8.,-41.,37.],[11.9,41.,92.]),("cameras",[24.,-29.,80.],[30.,29.,96.])];for c in 1..4{let ex=eyes(g)[c].0+2.;for (n,dy,dz) in [("outwards",1.,0.),("inwards",-1.,0.),("up",0.,1.),("down",0.,-1.)]{let mut ok=89;for a in 20..89{let(s,k)=(a as f64).to_radians().sin_cos();let mut t=3.;let mut hit=false;while t<90.{if skin(c,[ex+k*t,22.+dy*s*t,88.+dz*s*t],g).0< -0.05{hit=true;break}t+=0.5}if hit{ok=a-1;break}}println!("form {c}: view {n} free to {ok} deg from the middle")}for (n,a,b) in &bx{let mut m=9e9f64;let mut at=[0.;3];for i in 0..8{let p=[if i&1==0{a[0]}else{b[0]},if i&2==0{a[1]}else{b[1]},if i&4==0{a[2]}else{b[2]}];let mut d=-skin(c,p,g).0;if c==3{d=d.min(earcup(p))}if d<m{m=d;at=p}}println!("form {c}: {n} at least {m:.1} mm under the outside, at {at:?}")}
  let mut v=0.;let mut lo=[9e9f64;3];let mut hi=[-9e9f64;3];let mut z=33.;while z<175.{let mut y=-75.;while y<75.{let mut x=-100.;while x<80.{if skin(c,[x,y,z],g).0<0.{v+=3.375;for (k,w) in [x,y,z].iter().enumerate(){lo[k]=lo[k].min(*w);hi[k]=hi[k].max(*w)}}x+=1.5}y+=1.5}z+=1.5}println!("form {c}: {:.0} cm3, x {:.0}..{:.0}, width {:.0}, top {:.0}",v/1000.,lo[0],hi[0],hi[1]-lo[1],hi[2])}}

fn areas(g:&Grid){for c in 0..4{let h=0.9;let mut v=0.;let st=1.0;let mut z=34.;while z<165.{let mut y=0.5;while y<75.{let mut x=-95.;while x<70.{let p=[x,y,z];let d=|p:P|if c==0{g.at(p)}else{skin(c,p,g).0};let q=d(p);if q.abs()<3.{let e=0.5;let gr=len(std::array::from_fn(|k|{let mut a=p;let mut b=p;a[k]+=e;b[k]-=e;d(a)-d(b)})).clamp(0.3,3.);if (q/gr).abs()<h{v+=2.*st}}x+=st}y+=st}z+=st}let a=v/(2.*h)*1e-6;println!("form {c}: skin {:.4} m2, 3 mm thick at 1.07 g/cm3: {:.0} g",a,a*3e-3*1.07e6)}}
fn antenna(g:&Grid){// spot 5 mm under the skin with the most distance to metal (boards, cells, cooler, fan, motor, plugs, cameras); frame not counted, it will be redrawn
 let bx:[(P,P);9]=[([-31.,-37.,97.],[10.,37.,117.]),([-20.,-35.,117.],[-1.,35.,135.]),([-45.,-28.,46.5],[-33.6,28.,131.5]),([-55.,-20.,60.5],[-45.,20.,117.5]),([-64.,-25.,62.],[-54.,25.,112.]),([12.,-22.5,94.5],[21.,22.5,124.5]),([-24.5,-28.5,41.4],[32.5,28.5,93.5]),([-8.,-41.,37.],[11.9,41.,92.]),([24.,-29.,80.],[34.,29.,96.])];for c in 1..4{let mut best=vec![];let mut z=38.;while z<152.{let mut y=0.;while y<62.{let mut x=-80.;while x<60.{let p=[x,y,z];let d=skin(c,p,g).0;if d< -4.&&d> -6.5{let m=bx.iter().map(|(a,b)|len(std::array::from_fn(|k|(a[k]-p[k]).max(p[k]-b[k]).max(0.)))).fold(9e9,f64::min);best.push((m,p))}x+=2.}y+=2.}z+=2.}best.sort_by(|a,b|b.0.total_cmp(&a.0));for (n,f) in [("front",1.),("back",-1.)]{if let Some(b)=best.iter().find(|b|b.1[0]*f>0.){println!("form {c}: antenna {n}, best {:.0} mm from metal at {:?}",b.0,b.1)}}}}

// what a camera looking straight ahead sees through the eye: its entrance pupil sits back mm behind the skin, the glass has the drawn size
fn cams(g:&Grid){for c in 1..4{let(ex,n)=eyes(g)[c];let(ra,rb)=match c{1=>(8.6,8.6),2=>(12.0,12.0),_=>(8.4,9.6)};let t=norm([-n[1],n[0],0.]);let up=cr(n,t);let c0=[ex,22.,88.];
 for back in [3.0f64,6.,10.]{let o=[ex-back,22.,88.];
  let free=|h:f64,v:f64|->bool{let d=norm([1.,h.to_radians().tan(),v.to_radians().tan()]);let k=dot(sub(c0,o),n)/dot(d,n);if k<=0.{return false}let q=sub(add(o,d,k),c0);if (dot(q,t)/rb).hypot(dot(q,up)/ra)>1.{return false}let mut s=k+2.5;while s<110.{if skin(c,add(o,d,s),g).0< -0.05{return false}s+=0.4}true};
  let lim=|f:&dyn Fn(f64)->bool|{let mut a=0.;while a<88.&&f(a+1.){a+=1.}a};
  let s=[lim(&|a|free(a,0.)),lim(&|a|free(-a,0.)),lim(&|a|free(0.,a)),lim(&|a|free(0.,-a))];let mut o=format!("form {c}, pupil {back:.0} mm behind the glass: free outwards {:.0}, inwards {:.0}, up {:.0}, down {:.0} |",s[0],s[1],s[2],s[3]);
  for (h,v) in [(60.,39.),(111.1,68.3),(122.,76.)]{let(th,tv)=(f64::to_radians(h/2.).tan(),f64::to_radians(v/2.).tan());let(mut ok,mut all)=(0,0);for i in -20..=20{for j in -12..=12{all+=1;if free((th*i as f64/20.).atan().to_degrees(),(tv*j as f64/12.).atan().to_degrees()){ok+=1}}}o+=&format!(" {h}x{v}: {:.0} %",100.*ok as f64/all as f64)}println!("{o}")}}}

// how deep a square camera body may be behind the eye: body axis straight ahead at y 22, z 88. Stops at the wall (3 mm), then at motor and second board (1 mm gap)
fn camfit(g:&Grid){for c in 0..4{let ex=if c==0{46.8}else{eyes(g)[c].0};for s in [15.0f64,24.5,30.]{let h=s/2.;let sk=|p:P|if c==0{g.at(p)}else{skin(c,p,g).0};let cn=|x:f64|{let mut m=9e9f64;for i in 0..=8{for j in 0..=8{m=m.min(-sk([x,22.-h+s*i as f64/8.,88.-h+s*j as f64/8.]))}}m};let mut x=ex;while x>-10.&&cn(x)<3.{x-=0.25}let front=x;let hit=|x:f64|{let y=(22.-h).max(0.);let zl=88.-h;let zh=88.+h;(zl<88.&&(x-4.).hypot(y)<27.)||(zh>93.5&&x<22.&&x>11.&&22.-h<23.5)};let mut b=front;while b>-20.&&!hit(b){b-=0.25}println!("head {c}: body {s} x {s}: front edge {:.0} mm behind the glass, then {:.0} mm deep",ex-front,front-b)}}}

// hart's board, 64 x 23 x 11, outside the tunnel above the upper cell: best place and how far its corners stay under the skin
fn hartboard(g:&Grid){for c in 1..4{let mut best=(-99.0f64,0.,0.);for i in 0..30{let x0=-40.+i as f64*1.5;let z0=138.;let mut m=9e9f64;for k in 0..8{let p=[x0+if k&1>0{23.}else{0.},if k&2>0{32.}else{-32.},z0+if k&4>0{11.}else{0.}];m=m.min(-skin(c,p,g).0)}if m>best.0{best=(m,x0,z0)}}println!("head {c}: hart's board at x {:.0}..{:.0}, z 138..149: {:.1} mm under the skin",best.1,best.1+23.,best.0)}}
