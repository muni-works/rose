// Wire loop at the nod motor's closed end (robot's right): free disc round the nod axis; finger gaps round the neck at 47 mm visible, chest taken as a flat skin.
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
type Bx=(String,P,P);
fn main(){let o=S{b:0.,c:0.,w:0.,n:6.,e:57.};let(_,v)=lay(3.,-2.,12.,10.,-37.,100.);
 let v:Vec<Bx>=v.into_iter().filter(|q|!q.0.starts_with("fan")&&!q.0.starts_with("cell")).map(|mut q|{if q.0=="second board"{q.1=[28.,-24.,45.];q.2=[37.,24.,70.]}q}).chain([("wall".to_string(),[-37.,-41.,70.],[-22.5,1.,120.]),("48 V wires on the board".to_string(),[-37.,-28.,58.],[-27.,-2.,68.]),("fan".to_string(),[-20.,-25.,74.],[30.,25.,84.])]).collect();
 let near=|p:P|v.iter().map(|q|(dseg(q,p),q.0.clone())).fold((99.0f64,String::new()),|a,b|if b.0<a.0{b}else{a});
 for r in [20.0f64,22.]{for y1 in [28.0f64,31.,34.,37.,40.]{let(mut m,mut w,mut c)=(99.0f64,String::new(),99.0f64);for i in 0..72{let t=i as f64/72.*6.2831853;for y in [22.0f64,25.,y1]{let p=[AX+r*t.cos(),-y,50.+r*t.sin()];let q=near(p);if q.0<m{m=q.0;w=q.1}if p[2]>40.{c=c.min(dist(p,o))}}}
  // the turned neck top (r 25 to 28, r 17 to 30, r 15.2 to 32) against the disc
  let mut nk=99.0f64;for nod in [-25.5f64,0.,35.]{let(sn,cn)=nod.to_radians().sin_cos();for(rr,h)in[(25.0f64,28.0f64),(17.,30.),(15.2,32.)]{let l=64.-h;for i in 0..72{let a=i as f64*5f64.to_radians();for f in [0.5f64,0.75,1.]{let(e,y)=(rr*f*a.cos(),rr*f*a.sin());let(x,z)=(e*cn+l*sn,e*sn-l*cn);let d=(x.hypot(z)-r).max(0.).hypot((-y-y1).max(22.+y).max(0.));nk=nk.min(d)}}}}
  println!("disc r {r}, y -22..-{y1}: nearest {w} {m:.1}, side outside {c:.1}, neck top {nk:.1}")}}
 // finger gaps: head outside the skirt's foot (r 33) to the flat skin, and to the neck below the skirt (r 25, up to 20)
 let mut pt=vec![];let mut x=-90.0f64;while x<62.{let mut y=0.0f64;while y<62.{let mut z=31.0f64;while z<100.{if hull([x,y,z],o)<0.{pt.push([x,y,z]);break}z+=0.5}y+=2.}x+=2.}
 println!("azimuth: gap to skin, lever, nod | gap to neck r25/h20, lever, nod");
 for a in (0..=180).step_by(30){let(mut g,mut n)=((99.0f64,0.0f64,0.0f64),(99.0f64,0.0f64,0.0f64));for p in &pt{let(u,y)=(p[0]-AX,p[1]);if u.hypot(y)<33.||(y.atan2(u).to_degrees()-a as f64).abs()>15.{continue}let w=p[2]-50.;let lv=u.hypot(w);let mut k=-25.5f64;while k<=35.1{let(sn,cn)=k.to_radians().sin_cos();let(x,z)=(u*cn+w*sn,w*cn-u*sn+64.);if z<g.0{g=(z,lv,k)}let d=(x.hypot(y)-25.).max(0.).hypot((z-20.).max(0.));if d<n.0{n=(d,lv,k)}k+=2.42}}println!("{a}: {:.0} {:.0} {:.0} | {:.0} {:.0} {:.0}",g.0,g.1,g.2,n.0,n.1,n.2)}
 // straight front/back/side: opening between shoulder edge (r 25, 28 high) and the head, and how far a finger of a given width must push past the skirt line to touch both
 for(nm,sx,sy,nods)in[("front",1.0f64,0.0f64,[20.0f64,32.5,35.]),("back",-1.,0.,[-15.,-22.5,-25.5]),("side",0.,1.,[0.,32.5,35.])]{for nod in nods{let(sn,cn)=nod.to_radians().sin_cos();
  let hd=|r:f64,h:f64|->f64{let(x,y,z)=(r*sx,r*sy,h-64.);let p=[AX+x*cn-z*sn,y,50.+x*sn+z*cn];if hull(p,o)<0.{return -1.}let mut m=40.0f64;for i in 0..48{let t=i as f64/48.*6.2831853;let u=if sx!=0.{[t.cos(),0.,t.sin()]}else{[0.,t.cos(),t.sin()]};let mut k=0.0f64;while k<m{if hull(add(p,u,k),o)<0.{m=k;break}k+=0.25}}m};
  let nkd=|r:f64,h:f64|->f64{let d=|a:f64,b:f64|{(r-a).max(0.).hypot((h-b).max(0.))};d(25.,28.).min(d(17.,30.)).min(d(15.2,32.))};
  // skirt line in the neck's frame
  let fz={let mut z=30.0f64;while hull([AX+33.*sx,33.*sy,z],o)>0.&&z<60.{z+=0.1}z};let(fu,fw)=(33.*sx,fz-50.);let ft=if sx!=0.{[(fu*cn+fw*sn)*sx,fw*cn-fu*sn+64.]}else{[33.,fw*cn+64.]};let sk=|r:f64,h:f64|->f64{let(a,b)=([25.0f64,20.0f64],ft);let(dx,dy)=(b[0]-a[0],b[1]-a[1]);((r-a[0])*dy-(h-a[1])*dx)/dx.hypot(dy)};
  let mut t=format!("{nm} {nod}: edge to head {:.1}, skirt foot r {:.0} h {:.0}, ",hd(25.,28.),ft[0],ft[1]);
  for w in [6.0f64,8.,12.,16.]{let q=w/2.;let mut best=-99.0f64;let mut r=14.0f64;while r<48.{let mut h=20.0f64;while h<60.{if nkd(r,h)>=q-0.2&&nkd(r,h)<=q+0.6&&h>28.{let d=hd(r,h);if d>=q-0.2&&d<=q+0.6{best=best.max(sk(r,h)+q)}}h+=0.5}r+=0.5}t+=&if best< -90.{format!(" {w}: no squeeze;")}else{format!(" {w}: pushes in {:.1};",(w-best).max(0.))}}println!("{t}")}}
}
