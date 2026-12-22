// Mini: does the nod motor fit in the head? Neck axis 9 mm further back in the head (x -5), nod axis z 60. Simple boxes, picked shell, nothing measured.
type P=[f64;3];fn dot(a:P,b:P)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}fn len(p:P)->f64{dot(p,p).sqrt()}fn norm(a:P)->P{let l=len(a).max(1e-12);[a[0]/l,a[1]/l,a[2]/l]}fn add(a:P,b:P,s:f64)->P{[a[0]+s*b[0],a[1]+s*b[1],a[2]+s*b[2]]}
fn ell(p:P,c:P,r:P)->f64{let q=add(p,c,-1.);let k0=len([q[0]/r[0],q[1]/r[1],q[2]/r[2]]);let k1=len([q[0]/r[0]/r[0],q[1]/r[1]/r[1],q[2]/r[2]/r[2]]);if k1<1e-9{-r[1]}else{k0*(k0-1.)/k1}}
fn smin(a:f64,b:f64,k:f64)->f64{let h=(k-(a-b).abs()).max(0.)/k;a.min(b)-h*h*h*k/6.}fn smax(a:f64,b:f64,k:f64)->f64{-smin(-a,-b,k)}
fn rbox(p:P,c:P,h:P,r:f64)->f64{let d:P=std::array::from_fn(|k|(p[k]-c[k]).abs()-h[k]+r);len([d[0].max(0.),d[1].max(0.),d[2].max(0.)])+d[0].max(d[1]).max(d[2]).min(0.)-r}
fn ss(a:f64,b:f64,x:f64)->f64{let t=((x-a)/(b-a)).clamp(0.,1.);t*t*(3.-2.*t)}fn gs(x:f64,w:f64)->f64{(-(x/w).powi(2)).exp()}
fn cap2(p:[f64;2],a:[f64;2],b:[f64;2],r:f64)->f64{let(u,v)=([p[0]-a[0],p[1]-a[1]],[b[0]-a[0],b[1]-a[1]]);let h=((u[0]*v[0]+u[1]*v[1])/(v[0]*v[0]+v[1]*v[1])).clamp(0.,1.);(u[0]-h*v[0]).hypot(u[1]-h*v[1])-r}
const XF:f64=49.;const EZ:f64=91.;fn ey(c:usize)->f64{if c==2{22.}else{19.}}
// lens outline in the front view, negative inside. 0: two soft sockets joined, 1: tall shield
fn sup(y:f64,z:f64,a:f64,b:f64,n:f64)->f64{((y.abs()/a).powf(n)+(z.abs()/b).powf(n)).powf(1./n)-1.}

// B: how much further back the rear goes, c: how much fuller the rear edges get, w: wider low at the sides
#[derive(Clone,Copy)]struct S{b:f64,c:f64,w:f64,n:f64,e:f64}
fn body(p:P,s:S)->f64{let y=p[1].abs();let(x,z)=(p[0],p[2]);let side=len([x+14.,y+247.,z-91.])-300.;let top=len([x+15.,p[1],z+146.])-300.;let back=len([x-123.+s.b,p[1],z-91.])-200.;
 let mut d=smax(side,top,7.);d=smax(d,back,9.);
 for (v,k) in [(0.707*(y+z)-129.5,9.),(0.5*x+0.866*z-139.6,9.),(-0.6*x+0.8*z-147.-0.6*s.b-s.c,12.),(0.46*x-0.888*z+20.4-9.,7.),(0.954*y-0.3*z-29.6-s.w,9.),(0.707*(y-x)-76.5-0.707*s.b-s.c,12.)]{d=smax(d,v,k)}d}
fn egg(p:P,s:S)->f64{let x=p[0]+14.;let f=ss(-30.,25.,x);let n=2.25+0.75*f;let b=53.5;let rear=if x<0.{62.8+s.b+s.c}else{62.8+11.2*ss(-5.,45.,x)};let h=(((x/rear).abs()+1e-6).powf(n)+((p[1]/b).abs()+1e-6).powf(n)).powf(1./n);let z=p[2]-91.;let(c,m)=if z>0.{(62.5,2.25)}else{(67.,2.7)};let r=(h.powf(m)+((z/c).abs()+1e-6).powf(m)).powf(1./m);(r-1.)*len([x,p[1],z])*0.93/r.max(0.4)}
fn on(x:f64)->f64{1.-ss(-52.,-28.,x)}
fn hull(p:P,s:S)->f64{let d=whole(p,s);if p[0]< -20.{let q=s.e-0.004*p[1]*p[1]-p[2];smax(if q>0.{d+s.n*ss(0.,2.6,q)*on(p[0])}else{d},33.-p[2],2.5)}else{d}}
fn whole(p:P,s:S)->f64{let g=(p[0]-XF+260.).hypot(p[1])-260.;let mut d=0.30*egg(p,s)+0.70*body(p,s);d=smax(d,g-0.6,10.);d=smax(d,0.46*p[0]-0.888*p[2]+18.2,6.);d=smax(d,0.80*p[1].abs()+0.34*p[0]-0.50*p[2]-20.-s.w,9.);smax(d,33.-p[2],2.5)}
fn dist(p:P,s:S)->f64{let e=0.2;let g=len(std::array::from_fn(|a|{let mut u=p;let mut v=p;u[a]+=e;v[a]-=e;(hull(u,s)-hull(v,s))/(2.*e)}));-hull(p,s)/g.max(0.5)}
fn gap(l:P,h:P,s:S)->f64{let mut m=9e9f64;for i in 0..=6{for j in 0..=6{for k in 0..=6{if [i,j,k].iter().filter(|&&q|q==0||q==6).count()>=1{m=m.min(dist([l[0]+(h[0]-l[0])*i as f64/6.,l[1]+(h[1]-l[1])*j as f64/6.,l[2]+(h[2]-l[2])*k as f64/6.],s))}}}}m}


const AX:f64=-5.;const AZ:f64=60.;
// swept space of motor (r 23), its 4 mm of air and the bracket that turns round it: cylinder along y, r 29, half length 30
fn mot(a:P,b:P)->f64{let dx=(a[0]-AX).max(AX-b[0]).max(0.);let dz=(a[2]-AZ).max(AZ-b[2]).max(0.);let dy=(a[1]-24.).max(-24.-b[1]).max(0.);(dx.hypot(dz)-MR.with(|v|v.get())).max(0.).hypot(dy)}
fn bb(a:&(String,P,P),b:&(String,P,P))->f64{let d:P=std::array::from_fn(|k|(a.1[k]-b.2[k]).max(b.1[k]-a.2[k]));if d.iter().all(|v|*v<0.){d.iter().cloned().fold(-1e9,f64::max)}else{len(d.map(|v|v.max(0.)))}}
fn lay(b:f64,dz:f64,fin:f64,fan:f64,face:f64,cz:f64)->(S,Vec<(String,P,P)>){let s=S{b,c:4.,w:0.,n:0.,e:56.};let n=|t:&str|t.to_string();let mut v=vec![];
 v.push((n("cells, lower pair"),[-31.,-37.,cz],[10.,37.,cz+20.]));v.push((n("cell, upper"),[-19.5,-37.,cz+20.],[-1.5,37.,cz+38.5]));
 v.push((n("board with parts"),[face-5.8,-28.,46.5+dz],[face,28.,131.5+dz]));v.push((n("module"),[face-15.6,-25.,54.+dz],[face-5.8,25.,124.+dz]));v.push((n("heatsink and shroud"),[face-15.6-4.-fin-1.,-25.,54.+dz],[face-15.6,25.,124.+dz]));
 let ft=54.+dz-2.;let xc=face-15.6-(5.+fin)/2.;let lo=(xc-20.).min(-34.-40.).max(-200.);let _=lo;let fx=(xc-20.,xc+20.);
 v.push((n("fan left"),[fx.0,0.2,ft-fan],[fx.1,40.2,ft]));v.push((n("fan right"),[fx.0,-40.2,ft-fan],[fx.1,-0.2,ft]));
 for sg in [1.0f64,-1.]{let(a,b)=if sg>0.{(12.,38.)}else{(-38.,-12.)};v.push((n(if sg>0.{"camera left"}else{"camera right"}),[12.5,a,95.],[44.,b,121.]))}
 v.push((n("speaker"),[41.,-14.,55.],[47.,14.,83.]));v.push((n("second board"),[28.,-20.,49.],[37.,20.,79.]));(s,v)}
thread_local!{static MR:std::cell::Cell<f64> =const{std::cell::Cell::new(18.)};}
// the post itself (r 15.2, 1.5 mm of air) in the head's frame over the whole nod: true if a box touches it
fn post(a:P,b:P)->bool{for n in (-24..=34).step_by(2){let(sn,cn)=(n as f64).to_radians().sin_cos();let mut l=0.;while l<32.{// point on the post axis, l below the nod axis, turned the other way
 let p=[AX+l*sn,0.,AZ-l*cn];let d:P=std::array::from_fn(|k|(a[k]-p[k]).max(p[k]-b[k]).max(0.));if len(d)<16.7{return true}l+=3.}}false}
fn dseg(b:&(String,P,P),p:P)->f64{len(std::array::from_fn(|k|(b.1[k]-p[k]).max(p[k]-b.2[k]).max(0.)))}
// nogn's two-layer wall (9 free, 2 mineral, 0.5 steel, 3 air), 15 mm past the parts, whose half size is taken as 3 mm. SSD 22 x 30 x 5 on the same side of the board, beside the wall.
// Lid over the high opening for the sketch: follows the shell, stands `gap` off it, 2.5 thick. Writes f32 triangles with normals: 9 + 9 + material (0 lid, 2 dark hole).
fn main(){let a:Vec<String>=std::env::args().collect();let gap:f64=a[2].parse().unwrap();let s=S{b:0.,c:0.,w:0.,n:6.,e:57.};let sl:P=norm([-0.6,0.,0.8]);let gr=|p:P|->P{norm(std::array::from_fn(|k|{let mut u=p;let mut v=p;u[k]+=1.;v[k]-=1.;hull(u,s)-hull(v,s)}))};
 let sf=|y:f64,u:f64|->P{let q=add([-35.,y,105.],[-0.8,0.,-0.6],u);let(mut lo,mut hi)=(0.,80.);for _ in 0..30{let m=(lo+hi)/2.;if hull(add(q,sl,m),s)>0.{hi=m}else{lo=m}}add(q,sl,lo)};let u0=a[3].parse::<f64>().unwrap();
 let mut out:Vec<u8>=vec![];let mut tri=|t:[P;3],n:[P;3],m:f64|{for p in t.iter().chain(n.iter()){for x in p{out.extend((*x as f32).to_le_bytes())}}out.extend((m as f32).to_le_bytes())};
 // rounded outline by polar rings
 let edge=|t:f64,hw:f64,hl:f64|->(f64,f64){let(c,d)=(t.cos(),t.sin());let r=hl;let w=hw-r;(c.signum()*w*((c.abs()*6.).min(1.))+r*c,r*d)};let nt=160;let nr=14;
 let mut cap=|hw:f64,hl:f64,h0:f64,h1:f64,m:f64,round:f64|{let pt=|i:usize,j:usize|->(P,P){let(y,u)=edge(j as f64/nt as f64*6.2831853,hw,hl);let k=i as f64/nr as f64;let q=sf(y*k,u0+u*k);let n=gr(q);let d=hl*(1.-k);let drop=if d<round{round-(round*round-(round-d).powi(2)).max(0.).sqrt()}else{0.};let e=if d<round{(round-d)/round}else{0.};let l=(y*y+u*u).sqrt().max(1e-9);let o:P=[-0.8*u/l,y/l,-0.6*u/l];(add(q,n,h1-drop),norm(add([n[0]*(1.0f64-e*e).max(0.02).sqrt(),n[1]*(1.0f64-e*e).max(0.02).sqrt(),n[2]*(1.0f64-e*e).max(0.02).sqrt()],o,e)))};
  for i in 0..nr{for j in 0..nt{let(a,b,c,d)=(pt(i,j),pt(i,j+1),pt(i+1,j+1),pt(i+1,j));tri([a.0,b.0,c.0],[a.1,b.1,c.1],m);tri([a.0,c.0,d.0],[a.1,c.1,d.1],m)}}
  if h1>h0{for j in 0..nt{let f=|j:usize,h:f64|->(P,P){let(y,u)=edge(j as f64/nt as f64*6.2831853,hw,hl);let q=sf(y,u0+u);let l=(y*y+u*u).sqrt();(add(q,gr(q),h),[-0.8*u/l,y/l,-0.6*u/l])};let(a,b,c,d)=(f(j,h0),f(j+1,h0),f(j+1,h1-round),f(j,h1-round));tri([a.0,b.0,c.0],[a.1,b.1,c.1],m);tri([a.0,c.0,d.0],[a.1,c.1,d.1],m)}}};
 cap(38.,11.,gap,gap+2.5,0.,1.5);cap(34.,7.,0.,0.25,2.,0.01);std::fs::write(&a[1],out).unwrap();let c=sf(0.,u0);println!("centre x {:.0} z {:.0}",c[0],c[2]);
 // free height under a flat hand or board laid on the lid is `gap` at its edge: area of the slot all round
 let mut p=0.;let mut o=edge(0.,38.,11.);for j in 1..=nt{let e=edge(j as f64/nt as f64*6.2831853,38.,11.);p+=(e.0-o.0).hypot(e.1-o.1);o=e}println!("lid 76 x 22, edge {p:.0} mm long, slot {gap} mm: {:.1} cm2 all round",p*gap/100.)}
