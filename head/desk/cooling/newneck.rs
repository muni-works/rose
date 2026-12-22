// New neck (motor's edge r 25 to 4, cap r 17 to 8, stem r 10, axis 64): smallest gaps round the neck and the skirt's section through the middle at both hard ends (section.svg).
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
fn main(){let o=S{b:0.,c:0.,w:0.,n:6.,e:57.};let mut pt=vec![];let mut x=-90.0f64;while x<62.{let mut y=0.0f64;while y<62.{let mut z=31.0f64;while z<100.{if hull([x,y,z],o)<0.{pt.push([x,y,z]);break}z+=0.25}y+=1.5}x+=1.5}
 for (nm,r,h,mn) in [("edge r 25 at 4",25.0f64,4.0f64,20.0f64),("cap r 17 at 8",17.,8.,12.),("stem r 10 up to 30",10.,30.,10.)]{let mut m=vec![(99.0f64,0.0f64,0.0f64);7];for i in 0..=23{let k=-22.5+57.5*i as f64/23.;let(sn,cn)=k.to_radians().sin_cos();for p in &pt{let(u,y,w)=(p[0]-AX,p[1],p[2]-50.);if u.hypot(y)<mn{continue}let(x,z)=(u*cn+w*sn,w*cn-u*sn+64.);let d=(x.hypot(y)-r).max(0.).hypot((z-h).max(0.));let i=((y.atan2(u).to_degrees()/30.).round() as usize).min(6);if d<m[i].0{m[i]=(d,u.hypot(w),k)}}}println!("{nm}: {}",m.iter().map(|q|format!("{:.0}/{:.0}@{:.0}",q.0,q.1,q.2)).collect::<Vec<_>>().join(" | "))}
 let mut s=String::from("<svg xmlns='http://www.w3.org/2000/svg' width='1500' height='620' font-family='DejaVu Sans'><rect width='1500' height='620' fill='#fafafa'/>");
 for (j,(n,t)) in [(35.0f64,"35 down, front hard end"),(0.,"level"),(-22.5,"22.5 back, rear hard end")].iter().enumerate(){let(sn,cn)=n.to_radians().sin_cos();let(cx,cy)=(250.+500.*j as f64,520.0);let k=4.4;let f=|u:f64,w:f64|{let(x,z)=(u*cn+w*sn,w*cn-u*sn+64.);(cx-k*x,cy-k*z)};
  let mut d=String::new();for i in 0..=360{let a=(i as f64).to_radians();let mut r=0.0f64;while r<110.&&hull([AX+r*a.cos(),0.,60.+r*a.sin()],o)<0.{r+=0.2}let q=f(r*a.cos(),r*a.sin()+10.);d+=&format!("{}{:.1},{:.1}",if i==0{"M"}else{"L"},q.0,q.1)}
  s+=&format!("<clipPath id='c{j}'><rect x='{}' y='60' width='490' height='480'/></clipPath><g clip-path='url(#c{j})'><path d='{d}Z' fill='#dcdcda' stroke='#333' stroke-width='2'/>",cx-245.);
  for (r,a,b,c) in [(25.0f64,-10.0f64,4.0f64,"#777"),(17.,4.,8.,"#888"),(10.,8.,50.,"#999")]{s+=&format!("<rect x='{:.1}' y='{:.1}' width='{:.1}' height='{:.1}' fill='{c}'/>",cx-k*r,cy-k*b,2.*k*r,k*(b-a))}
  s+=&format!("<line x1='{}' x2='{}' y1='{cy}' y2='{cy}' stroke='#333' stroke-width='2'/>",cx-245.,cx+245.);let mut l=vec![];
  for sg in [1.0f64,-1.]{let mut z=30.0f64;while hull([AX+33.*sg,0.,z],o)>0.{z+=0.05}let q=f(33.*sg,z-50.);let p=(cx-k*25.*sg,cy-k*4.);s+=&format!("<line x1='{:.1}' y1='{:.1}' x2='{:.1}' y2='{:.1}' stroke='#c0392b' stroke-width='5'/>",p.0,p.1,q.0,q.1);l.push((p.0-q.0).hypot(p.1-q.1)/k)}
  s+=&format!("</g><text x='{}' y='40' font-size='20' font-weight='700'>{t}</text><text x='{}' y='570' font-size='17'>cover, straight: front {:.0} mm, back {:.0} mm</text>",cx-235.,cx-235.,l[0],l[1]);println!("{t}: front {:.1} back {:.1}",l[0],l[1])}
 s+="<text x='15' y='604' font-size='17' fill='#b02a1e'>SECTION THROUGH THE MIDDLE, DO NOT MAKE. Face to the left. Calculated, straight line instead of folds, no tolerances. Grey: neck. Red: soft cover.</text></svg>";std::fs::write("section.svg",s).unwrap()}
