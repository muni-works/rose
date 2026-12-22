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
// Filter for the gas: 50 cm2 across, 25 mm deep, any shape, between chamber and high opening. arg: crown raised by H mm (stretched at z 115), chamber top. Free = 4 mm in from the outside, 1.5 to parts; then 3 mm for its own walls all round.
fn main(){let g:Vec<f64>=std::env::args().skip(1).map(|s|s.parse().unwrap()).collect();let(h,top)=(g[0],g[1]);let n=|t:&str|t.to_string();let s=S{b:3.,c:4.,w:0.,n:6.,e:56.};let up=|p:P|->P{[p[0],p[1],if p[2]>115.+h{p[2]-h}else{p[2].min(115.)}]};let(_,v)=lay(3.,-2.,12.,10.,-37.,100.);let mut v:Vec<_>=v.into_iter().filter(|q|!q.0.starts_with("fan")&&!q.0.starts_with("cell")).map(|mut q|{if q.0.starts_with("cam"){q.1[2]+=1.;q.2[2]+=1.}if q.0=="second board"{q.1[2]-=4.;q.2[2]-=4.}q}).collect();
 v.push((n("wall"),[-37.,-41.,54.],[-22.5,1.,104.]));v.push((n("fan"),[-19.5,-26.5,77.5],[33.5,26.5,88.]));v.push((n("chamber"),[-21.,-43.,90.],[11.,43.,top]));
 let lo=[-80i32,-54,86];let dim=[126usize,108,110];let id=|i:usize,j:usize,k:usize|(i*dim[1]+j)*dim[2]+k;let mut f=vec![0i32;dim[0]*dim[1]*dim[2]];
 let fv=std::sync::Mutex::new(&mut f);std::thread::scope(|sc|{for th in 0..4usize{let(fv,v)=(&fv,&v);sc.spawn(move||{for i in (th..dim[0]).step_by(4){let mut r=vec![0i32;dim[1]*dim[2]];for j in 0..dim[1]{for k in 0..dim[2]{let p=[lo[0] as f64+i as f64+0.5,lo[1] as f64+j as f64+0.5,lo[2] as f64+k as f64+0.5];let q=up(p);if hull(q,s)> -2.5||v.iter().any(|b|dseg(b,p)<(if b.0=="chamber"{0.5}else{1.4}))||dist(q,s)<4.{continue}r[j*dim[2]+k]=1}}let o=id(i,0,0);fv.lock().unwrap()[o..o+r.len()].copy_from_slice(&r)}});}});
 // take 3 mm off for the filter's walls (box shaped)
 let mut e=vec![0i32;f.len()];for i in 3..dim[0]-3{for j in 3..dim[1]-3{for k in 3..dim[2]-3{let mut ok=true;for (a,b,c) in [(-3i32,0i32,0i32),(3,0,0),(0,-3,0),(0,3,0),(0,0,-3),(0,0,3),(0,0,0)]{if f[id((i as i32+a) as usize,(j as i32+b) as usize,(k as i32+c) as usize)]==0{ok=false;break}}if ok{e[id(i,j,k)]=1}}}}
 // plates lying flat: columns with 25 mm free, by where they start; plates standing (depth along x)
 let mut best=(0,0);for k0 in 3..dim[2]-28{let mut a=0;for i in 0..dim[0]{for j in 0..dim[1]{if (0..25).all(|k|e[id(i,j,k0+k)]==1){a+=1}}}if a>best.0{best=(a,k0 as i32+lo[2])}}
 let mut bx=(0,0);for i0 in 3..dim[0]-28{let mut a=0;for j in 0..dim[1]{for k in 0..dim[2]{if (0..25).all(|i|e[id(i0+i,j,k)]==1){a+=1}}}if a>bx.0{bx=(a,i0 as i32+lo[0])}}
 let _=(best,bx);for ax in [0usize,1,2]{let mut top_:Vec<(i32,String)>=vec![];let ot=[(ax+1)%3,(ax+2)%3];for s0 in 3..dim[ax]-28{let mut m=vec![false;dim[ot[0]]*dim[ot[1]]];for u in 0..dim[ot[0]]{for w in 0..dim[ot[1]]{m[u*dim[ot[1]]+w]=(0..25).all(|k|{let mut p=[0;3];p[ax]=s0+k;p[ot[0]]=u;p[ot[1]]=w;let q=[p[0] as i32+lo[0],p[1] as i32+lo[1],p[2] as i32+lo[2]];e[id(p[0],p[1],p[2])]==1&&!(q[0]>=12&&q[0]<=43&&q[1].abs()<=11&&q[2]>=100&&q[2]<=132)})}}
  let mut seen=m.iter().map(|x|!x).collect::<Vec<_>>();for st in 0..m.len(){if seen[st]{continue}let mut q=vec![st];seen[st]=true;let(mut c,mut a,mut b)=(0,[999i32;2],[-999i32;2]);while let Some(x)=q.pop(){c+=1;let(u,w)=(x/dim[ot[1]],x%dim[ot[1]]);for (i,v) in [u,w].iter().enumerate(){a[i]=a[i].min(*v as i32+lo[ot[i]]);b[i]=b[i].max(*v as i32+lo[ot[i]]+1)}for (du,dw) in [(-1i32,0i32),(1,0),(0,-1),(0,1)]{let(nu,nw)=(u as i32+du,w as i32+dw);if nu<0||nw<0||nu>=dim[ot[0]] as i32||nw>=dim[ot[1]] as i32{continue}let j=nu as usize*dim[ot[1]]+nw as usize;if !seen[j]{seen[j]=true;q.push(j)}}}
   let nm=["x","y","z"];if c>300{top_.push((c,format!("{:.1} cm2: {} {}..{}, {} {}..{}, {} {}..{}",c as f64/100.,nm[ax],s0 as i32+lo[ax],s0 as i32+lo[ax]+25,nm[ot[0]],a[0],b[0],nm[ot[1]],a[1],b[1])))}}}top_.sort_by_key(|t|-t.0);println!("25 deep along {}:",["x","y","z"][ax]);for t in top_.iter().take(3){println!("  {}",t.1)}}}
