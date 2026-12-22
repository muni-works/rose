// RobStride nod motor (46 across, 44 long) in the head: on the nod axis (body fixed to the head) or beside it with belt or link. Joint search with the closed chamber for one cell and a 50 x 50 x 10 fan. Boxes, picked shell, nothing measured.
type P=[f64;3];fn dot(a:P,b:P)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}fn len(p:P)->f64{dot(p,p).sqrt()}fn norm(a:P)->P{let l=len(a).max(1e-12);[a[0]/l,a[1]/l,a[2]/l]}fn add(a:P,b:P,s:f64)->P{[a[0]+s*b[0],a[1]+s*b[1],a[2]+s*b[2]]}
fn ell(p:P,c:P,r:P)->f64{let q=add(p,c,-1.);let k0=len([q[0]/r[0],q[1]/r[1],q[2]/r[2]]);let k1=len([q[0]/r[0]/r[0],q[1]/r[1]/r[1],q[2]/r[2]/r[2]]);if k1<1e-9{-r[1]}else{k0*(k0-1.)/k1}}
fn smin(a:f64,b:f64,k:f64)->f64{let h=(k-(a-b).abs()).max(0.)/k;a.min(b)-h*h*h*k/6.}fn smax(a:f64,b:f64,k:f64)->f64{-smin(-a,-b,k)}
fn rbox(p:P,c:P,h:P,r:f64)->f64{let d:P=std::array::from_fn(|k|(p[k]-c[k]).abs()-h[k]+r);len([d[0].max(0.),d[1].max(0.),d[2].max(0.)])+d[0].max(d[1]).max(d[2]).min(0.)-r}
fn ss(a:f64,b:f64,x:f64)->f64{let t=((x-a)/(b-a)).clamp(0.,1.);t*t*(3.-2.*t)}fn gs(x:f64,w:f64)->f64{(-(x/w).powi(2)).exp()}
fn cap2(p:[f64;2],a:[f64;2],b:[f64;2],r:f64)->f64{let(u,v)=([p[0]-a[0],p[1]-a[1]],[b[0]-a[0],b[1]-a[1]]);let h=((u[0]*v[0]+u[1]*v[1])/(v[0]*v[0]+v[1]*v[1])).clamp(0.,1.);(u[0]-h*v[0]).hypot(u[1]-h*v[1])-r}
const XF:f64=49.;const EZ:f64=91.;fn ey(c:usize)->f64{if c==2{22.}else{19.}}
fn sup(y:f64,z:f64,a:f64,b:f64,n:f64)->f64{((y.abs()/a).powf(n)+(z.abs()/b).powf(n)).powf(1./n)-1.}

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
fn post(a:P,b:P)->bool{for n in (-24..=34).step_by(2){let(sn,cn)=(n as f64).to_radians().sin_cos();let mut l=0.;while l<32.{// point on the post axis, l below the nod axis, turned the other way
 let p=[AX+l*sn,0.,AZ-l*cn];let d:P=std::array::from_fn(|k|(a[k]-p[k]).max(p[k]-b[k]).max(0.));if len(d)<16.7{return true}l+=3.}}false}
fn dseg(b:&(String,P,P),p:P)->f64{len(std::array::from_fn(|k|(b.1[k]-p[k]).max(p[k]-b.2[k]).max(0.)))}
type B=([f64;3],[f64;3]);
// distance between a cylinder (axis 0 x, 1 y, 2 z) and a box
fn cb(c:P,ax:usize,r:f64,h:f64,b:&B)->f64{let(u,w)=((ax+1)%3,(ax+2)%3);let du=(b.0[u]-c[u]).max(c[u]-b.1[u]).max(0.);let dw=(b.0[w]-c[w]).max(c[w]-b.1[w]).max(0.);let da=(b.0[ax]-c[ax]-h).max(c[ax]-h-b.1[ax]).max(0.);(du.hypot(dw)-r).max(0.).hypot(da)-if du.hypot(dw)<r&&da==0.{1.}else{0.}}
fn gb(a:&B,b:&B)->f64{len(std::array::from_fn(|k|(a.0[k]-b.1[k]).max(b.0[k]-a.1[k]).max(0.)))}
fn at(c:P,h:P)->B{(std::array::from_fn(|k|c[k]-h[k]),std::array::from_fn(|k|c[k]+h[k]))}
fn cs(c:P,ax:usize,r:f64,h:f64,s:S)->f64{let mut m=99.0f64;for i in 0..16{let t=i as f64/16.*6.2831853;for e in [-h,0.,h]{let mut p=c;p[ax]+=e;p[(ax+1)%3]+=r*t.cos();p[(ax+2)%3]+=r*t.sin();m=m.min(dist(p,s));if m<0.{return m}}}m}
fn main(){let a:Vec<f64>=std::env::args().skip(1).map(|s|s.parse().unwrap()).collect();// mode 0 on axis, 1 beside; axis x, z; wall to x; fan 0/1; second board 0/1; ssd 0/1; half width of the neck's top
 let(mode,ax,az,wx,wf,sec,ssd,hw,r,h,chh,fs,wz,gp)=(a[0],a[1],a[2],a[3],a[4]>0.5,a[5]>0.5,a[6]>0.5,a[7],a[8],a[9]/2.,a[10]/2.,a[11]/2.,a[12],a[13]);let s=S{b:3.,c:4.,w:0.,n:6.,e:56.};let(_,v)=lay(3.,-2.,12.,10.,-37.,100.);
 let mut o:Vec<(String,B)>=v.into_iter().filter(|q|!q.0.starts_with("fan")&&!q.0.starts_with("cell")&&(sec||q.0!="second board")).map(|q|{let mut b=(q.1,q.2);if q.0.starts_with("cam"){b.0[2]+=1.;b.1[2]+=1.}if q.0=="second board"{b.0[2]-=4.;b.1[2]-=4.}(q.0,b)}).collect();
 o.push(("wall".into(),([-37.,-41.,wz],[wx,1.,104.])));if ssd{o.push(("ssd".into(),([-37.,5.,46.],[-32.,27.,76.])))}
 // moving neck, sampled in the head's frame: a pair of cheeks beside the motor and the post under it, or a slim top on the axis
 let mut nk:Vec<P>=vec![];for nod in (-24..=34).step_by(2){let(sn,cn)=(nod as f64).to_radians().sin_cos();let mut l= -13.0f64;while l<34.{let mut e= -13.0f64;while e<=13.{let rr=l.hypot(e);if (l>0.||rr<=13.)&&rr<40.{let(x,z)=(ax+e*cn+l*sn,az+e*sn-l*cn);for y in [-30.0f64,-26.,-22.,-15.,-8.,0.,8.,15.,22.,24.,26.,30.,-24.]{let ok=if mode<0.5{(y.abs()>h+1.&&y.abs()<=h+9.)||(rr>r+2.&&y.abs()<=hw)}else{y.abs()<=hw};if ok&&z>33.{nk.push([x,y,z])}}}e+=3.25}l+=3.}}
 let nb=|b:&B,m:f64|nk.iter().any(|p|dseg(&(String::new(),b.0,b.1),*p)<m);
 let mut hit=String::new();for q in &o{let d=nk.iter().map(|p|dseg(&(String::new(),q.1.0,q.1.1),*p)).fold(99.,f64::min);if d<2.5{hit+=&format!(" {} {d:.1}",q.0)}}if !hit.is_empty(){println!("  neck too close to:{hit}")}
 let free=|b:&B,m:f64|o.iter().all(|q|gb(b,&q.1)>=m);
 let mut ch:Vec<B>=vec![];for h in [[16.0f64,43.,chh]]{for i in 0..46{for k in 0..46{for j in -1..=1{let c=[-24.+i as f64,2.*j as f64,84.+k as f64];let b=at(c,h);if free(&b,1.4)&&!nb(&b,2.)&&gap(b.0,b.1,s)>=3.8{ch.push(b)}}}}}
 let mut fa:Vec<B>=vec![];if wf{for h in [[fs,fs,5.],[5.,fs,fs]]{for i in 0..40{for k in 0..60{for j in -3..=3{let c=[-34.+2.*i as f64,4.*j as f64,48.+k as f64];let b=at(c,h);if free(&b,1.5)&&!nb(&b,2.5)&&gap(b.0,b.1,s)>=5.{fa.push(b)}}}}}}
 if !ch.is_empty(){println!("  chamber bottom z {:.0} to {:.0}",ch.iter().map(|b|b.0[2]).fold(999.,f64::min),ch.iter().map(|b|b.0[2]).fold(0.,f64::max))} let mut mo:Vec<(P,usize,f64)>=vec![];
 if mode<0.5{let c=[ax,0.,az];let g=o.iter().map(|q|(cb(c,1,r,h,&q.1),q.0.clone())).fold((99.,String::new()),|a,b|if b.0<a.0{b}else{a});println!("  motor on the axis: {:.1} to {}, {:.1} to the outside",g.0,g.1,cs(c,1,r,h,s));mo.push((c,1,g.0))}
 else{for x in 0..3{for i in 0..45{for k in 0..50{for j in -8..=8{let c=[-34.+2.*i as f64,4.*j as f64,40.+2.*k as f64];let g=o.iter().map(|q|cb(c,x,r,h,&q.1)).fold(99.,f64::min);if g<1.5{continue}if nk.iter().any(|p|cb(c,x,r,h,&(*p,*p))<2.){continue}if cs(c,x,r,h,s)<4.{continue}mo.push((c,x,g))}}}}}
 let mut pair=0;let mut best=(-1.0f64,String::new());let mut no=(-1.0f64,String::new());for m in &mo{let c2:Vec<&B>=ch.iter().filter(|b|cb(m.0,m.1,r,h,b)>=1.5).collect();if c2.is_empty(){continue}pair+=1;for b in &c2{let q=m.2.min(cb(m.0,m.1,r,h,b));if q>no.0{no=(q,format!("motor axis {} at {:?}, chamber {:?}..{:?}",["x","y","z"][m.1],m.0,b.0,b.1))}
   for f in &fa{let g=gb(b,f).min(cb(m.0,m.1,r,h,f));if g>=gp&&g>best.0{best=(g,format!("motor axis {} at {:?}, chamber {:?}..{:?}, fan {:?}..{:?}",["x","y","z"][m.1],m.0,b.0,b.1,f.0,f.1))}}}}
 println!("mode {mode} axis {ax} {az} wall {wx} second {sec} ssd {ssd} hw {hw}: motor places {}, chamber {}, fan {}, motor+chamber {pair} best {:.1} {}\n   all three: {:.1} {}",mo.len(),ch.len(),fa.len(),no.0,no.1,best.0,best.1)}
