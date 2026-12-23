// Neck's middle part under load, in small blocks, straight from the sizes in middle.mjs. Calculated, nothing tested.
// Held at the pad on the turn motor's disc. The nod motor is a stiff can that touches the uprights only round its screws. rustc -O middle_push.rs && ./middle_push 0.5 24.5 4.8 LOAD (0 to 4)
use std::f64::consts::PI;type V=[f64;3];
const AX:f64=74.;const EM:f64=69000.;const NU:f64=0.33;const ZF:f64=54.;
fn cone_cut(d:f64,t:f64)->bool{d<1.7||(t>=0.&&d<1.7+(1.7-t).max(0.)/1.7*1.4)} // t: depth from the outside face
fn part(p:V,ro:f64,arm:f64)->bool{let(x,y,z)=(p[0],p[1],p[2]);let r=x.hypot(y);let(q0,ay)=((z-AX).hypot(x),y.abs());
 // feet: solid under the round nod motor, 2.0 of radius up the inside of the uprights, 2.0 out on the plate
 let ra=if ay<20.{25.}else if ay<22.{27.-(4.-(ay-20.).powi(2)).sqrt()*1.-0.}else{0.};let ra=if ay>=20.&&ay<22.{25.-(2.-(4.-(ay-20.).powi(2)).sqrt())}else{ra};
 if ay>16.&&ay<22.&&z>47.9{if q0<ra{return false}let w=12.+if z<52.3{2.-(4.-(52.3-z.max(50.3)).powi(2)).max(0.).sqrt()}else{0.};if z<ZF&&x.abs()<w{return true}}
 if ay>=22.&&ay<23.5&&z>49.2&&z<56.5{let w=if z<52.{12.2+(z-49.2)*1.35}else{16.+(z-52.)*0.22};if x.abs()<w&&(y<0.||q0>17.6)&&!(y<0.&&{let a=(-14.5f64).to_radians();cone_cut((x-19.25*a.sin()).hypot(z-AX+19.25*a.cos()),3.-(ay-22.))}){return true}}
 if z<44.6{return false}
 if z<50.3{ // plate
  let mut s=if z<45.4{r<16.}else{r<24.4};if s{for i in 0..6{let a=i as f64*PI/3.;let d=(x-12.*a.cos()).hypot(y-12.*a.sin());if d<2.2||(z>48.1&&d<2.2+(z-48.1)){s=false}}
   for a in[30f64,150.,270.]{let a=a.to_radians();if z<48.&&(x-9.5*a.cos()).hypot(y-9.5*a.sin())<2.03{s=false}}
   let a=(y.atan2(-x)).to_degrees().abs();if z<47.9&&r>17.4&&a<77.6{s=false}if r>23.6&&a<58.{s=false}}
  if s{return true}}
 let q=(z-AX).hypot(x);let lerp=|t:&[(f64,f64)]|{if z<t[0].0||z>t[t.len()-1].0{return -1.}let mut i=0;while z>t[i+1].0{i+=1}t[i].1+(z-t[i].0)/(t[i+1].0-t[i].0)*(t[i+1].1-t[i].1)};
 let up=|d:f64|(d>=0.&&d<3.)&&(q<ro||x.abs()<lerp(&[(49.2,3.9),(50.,6.3),(52.,10.9),(54.,14.),(60.,14.)]));
 if y>0.{let d=y-22.;if !up(d)||q<17.6{return false}
  let(zz,f,b)=(z-AX,20f64.to_radians(),19f64.to_radians());if x*f.cos()-zz*f.sin()<arm&& -x*b.cos()-zz*b.sin()<arm&&zz>0.{return false}
  for a in[45f64,90.,135.,-45.,-90.,-135.]{let a=a.to_radians();if cone_cut((x-20.75*a.sin()).hypot(z-AX+20.75*a.cos()),3.-d){return false}}true}
 else{let d=-y-22.;if d>=3.&&d<6.3{return q<8.}if !up(d)||z>84.{return false}for a in[75.5f64,-14.5,-104.5]{let a=a.to_radians();if cone_cut((x-19.25*a.sin()).hypot(z-AX+19.25*a.cos()),3.-d){return false}}true}}
fn motor(p:V,h:f64)->bool{let q=(p[2]-AX).hypot(p[0]);if q>22.9||p[1].abs()>22.{return false}if p[1].abs()<22.-h{return q>18.||p[1].abs()>19.5}
 let(l,rr):(&[f64],f64)=if p[1]>0.{(&[0.,45.,90.,135.,-45.,-90.,-135.],20.75)}else{(&[75.5,-14.5,-104.5],19.25)};l.iter().any(|a|{let a=a.to_radians();(p[0]-rr*a.sin()).hypot(p[2]-AX+rr*a.cos())<3.})}
fn main(){let a:Vec<f64>=std::env::args().skip(1).map(|v|v.parse().unwrap()).collect();let h=a[0];let ro=*a.get(1).unwrap_or(&24.5);let arm=*a.get(2).unwrap_or(&4.8);
 let o:V=[-25.,-22.-(6.5/h).ceil()*h,44.6];let n=[(50./h).ceil() as usize,(53.5/h).ceil() as usize+2,(54./h).ceil() as usize];
 let mut kind=vec![0u8;n[0]*n[1]*n[2]];let c=|i:usize,j:usize,k:usize|->V{[o[0]+(i as f64+0.5)*h,o[1]+(j as f64+0.5)*h,o[2]+(k as f64+0.5)*h]};
 let(mut el,mut ek,mut ec)=(vec![],vec![],vec![]);let nid=|i:usize,j:usize,k:usize|i+(n[0]+1)*(j+(n[1]+1)*k);let mut map=vec![u32::MAX;(n[0]+1)*(n[1]+1)*(n[2]+1)];let mut pos:Vec<V>=vec![];let mut vol=0.;
 for k in 0..n[2]{for j in 0..n[1]{for i in 0..n[0]{let p=c(i,j,k);let t=if part(p,ro,arm){vol+=h*h*h;1}else if motor(p,h){2}else{0};kind[i+n[0]*(j+n[1]*k)]=t;if t==0{continue}
  let e:[u32;8]=std::array::from_fn(|q|{let m=nid(i+(q&1),j+(q>>1&1),k+(q>>2&1));if map[m]==u32::MAX{map[m]=pos.len() as u32;pos.push([o[0]+(i+(q&1)) as f64*h,o[1]+(j+(q>>1&1)) as f64*h,o[2]+(k+(q>>2&1)) as f64*h])}map[m]});el.push(e);ek.push(t);ec.push(p)}}}
 let nn=pos.len();println!("{} blocks of {h}, {:.2} cm3, {:.1} g in aluminium",el.len(),vol/1000.,vol*2.7e-3);
 // block stiffness with bubble modes, so bending is right
 let cc=EM/((1.+NU)*(1.-2.*NU));let mut d=[[0.;6];6];for i in 0..3{for j in 0..3{d[i][j]=cc*if i==j{1.-NU}else{NU}}d[i+3][i+3]=cc*(1.-2.*NU)/2.}
 let g=1./3f64.sqrt();let bm=|s:V|->[[f64;33];6]{let mut b=[[0.;33];6];for m in 0..11{let gr:V=if m<8{let sg:V=std::array::from_fn(|q|if m>>q&1==1{1.}else{-1.});[sg[0]*(1.+sg[1]*s[1])*(1.+sg[2]*s[2])/8.,sg[1]*(1.+sg[0]*s[0])*(1.+sg[2]*s[2])/8.,sg[2]*(1.+sg[0]*s[0])*(1.+sg[1]*s[1])/8.]}else{std::array::from_fn(|q|if q==m-8{-2.*s[q]}else{0.})};let gr=gr.map(|v|v*2./h);let u=3*m;b[0][u]=gr[0];b[1][u+1]=gr[1];b[2][u+2]=gr[2];b[3][u]=gr[1];b[3][u+1]=gr[0];b[4][u+1]=gr[2];b[4][u+2]=gr[1];b[5][u]=gr[2];b[5][u+2]=gr[0]}b};
 let mut kf=vec![[0.;33];33];for q in 0..8{let b=bm(std::array::from_fn(|m|if q>>m&1==1{g}else{-g}));let db:Vec<[f64;33]>=(0..6).map(|i|std::array::from_fn(|c|(0..6).map(|j|d[i][j]*b[j][c]).sum())).collect();for i in 0..33{for j in 0..33{for m in 0..6{kf[i][j]+=b[m][i]*db[m][j]*h*h*h/8.}}}}
 let mut rec=vec![[0.;33];33];for i in 0..33{rec[i][i]=1.} // condense the nine bubble unknowns
 for p in (24..33).rev(){let v=kf[p][p];let row=kf[p];for i in 0..p{let f=kf[i][p]/v;for j in 0..p{kf[i][j]-=f*row[j]}}rec[p]=std::array::from_fn(|j|if j<p{-row[j]/v}else{0.})}
 let fix:Vec<bool>=pos.iter().map(|p|p[2]<44.61).collect();
 let mul=|x:&[f64]|->Vec<f64>{let nt=4;let cs=el.len().div_ceil(nt);let ps:Vec<(usize,Vec<f64>)>=std::thread::scope(|s|{let hs:Vec<_>=el.chunks(cs).map(|c|{let kf=&kf;s.spawn(move||{let lo=c.iter().flatten().min().unwrap().clone() as usize;let hi=c.iter().flatten().max().unwrap().clone() as usize;let mut y=vec![0.;3*(hi-lo+1)];for e in c{let mut u=[0.;24];for q in 0..8{for m in 0..3{u[3*q+m]=x[3*e[q] as usize+m]}}for q in 0..8{for m in 0..3{let r=&kf[3*q+m];let mut s=0.;for j in 0..24{s+=r[j]*u[j]}y[3*(e[q] as usize-lo)+m]+=s}}}(lo,y)})}).collect();hs.into_iter().map(|h|h.join().unwrap()).collect()});let mut y=vec![0.;3*nn];for(lo,p)in ps{for(i,v)in p.iter().enumerate(){y[3*lo+i]+=v}}for i in 0..nn{if fix[i]{for m in 0..3{y[3*i+m]=0.}}}y};
 let mut dg=vec![0.;3*nn];for e in &el{for q in 0..8{for m in 0..3{dg[3*e[q] as usize+m]+=kf[3*q+m][3*q+m]}}}
 let disc:Vec<usize>=(0..nn).filter(|&i|{let p=pos[i];(p[1]-(22.-h)).abs()<h*0.6&&(p[2]-AX).hypot(p[0])<15.}).collect();let boss:Vec<usize>=(0..nn).filter(|&i|{let p=pos[i];p[1]< -25.2&&(p[2]-AX).hypot(p[0])<8.2}).collect();
 let body:Vec<usize>=(0..nn).filter(|&i|{let p=pos[i];p[1].abs()<15.&&{let q=(p[2]-AX).hypot(p[0]);q>20.&&q<22.95}}).collect();
 let horn=|fw:bool|->Vec<usize>{(0..nn).filter(|&i|{let p=pos[i];let zz=p[2]-AX;let q=zz.hypot(p[0]);if p[1]<21.9||zz<0.||q<17.6||p[0]*(if fw{1.}else{-1.})<0.{return false}let t=(if fw{20f64}else{19.}).to_radians();let s=p[0].abs()*t.cos()-zz*t.sin()-arm;s>-h&&s<h*0.8}).collect()};
 let groove:Vec<usize>=(0..nn).filter(|&i|{let p=pos[i];let a=p[1].atan2(-p[0]).to_degrees();p[2]>45.3&&p[2]<47.9&&{let r=p[0].hypot(p[1]);r>18.&&r<23.5}&&(a-77.6).abs()*PI/180.*20.75<h*0.8&&p[1]>0.}).collect();
 let add=|f:&mut Vec<f64>,s:&[usize],v:V|{for &i in s{for m in 0..3{f[3*i+m]+=v[m]/s.len() as f64}}};let torque=|f:&mut Vec<f64>,t:f64|{let w:f64=body.iter().map(|&i|(pos[i][2]-AX).powi(2)+pos[i][0].powi(2)).sum();for &i in &body{let p=pos[i];f[3*i]+=t*(p[2]-AX)/w;f[3*i+2]-=t*p[0]/w}}; // about y
 let only=a.get(3).map(|v|*v as usize);for case in 0..5{if only.is_some_and(|o|o!=case){continue}let mut f=vec![0.;3*nn];let name=match case{
  0=>{add(&mut f,&disc,[0.,100.,0.]);let c=10700./51.;add(&mut f,&disc,[0.,0.,-c]);add(&mut f,&boss,[0.,0.,c]);"100 N sideways on the crown"}
  1|2=>{let fw=case==1;let s=if fw{1.}else{-1.};let t=(if fw{20f64}else{19.}).to_radians();let h=horn(fw);let c:V={let mut c=[0.;3];for &i in &h{for m in 0..3{c[m]+=pos[i][m]/h.len() as f64}}c};let n:V=[s*t.cos(),0.,-t.sin()];let lever=((c[2]-AX)*n[0]-c[0]*n[2]).abs();let fo=16200./lever;add(&mut f,&h,n.map(|v|v*fo));add(&mut f,&disc,n.map(|v|-v*fo));add(&mut f,&disc,[s*50.,0.,0.]);add(&mut f,&boss,[s*50.,0.,0.]);torque(&mut f,-s*5500.);if fw{"100 N forward on the crown and the nod motor at 5.5 Nm, on the stop"}else{"100 N backward and the nod motor at 5.5 Nm, on the stop"}}
  3=>{add(&mut f,&groove,[-265.*0.977,-265.*0.215,0.].map(|v:f64|-v));"turn motor at 5.5 Nm on the turn stop"}
  _=>{add(&mut f,&disc,[0.,70.7,0.]);let c=7570./51.;add(&mut f,&disc,[0.,0.,-c]);add(&mut f,&boss,[0.,0.,c]);add(&mut f,&disc,[35.4,0.,0.]);add(&mut f,&boss,[35.4,0.,0.]);let h=horn(true);let t=20f64.to_radians();let n:V=[t.cos(),0.,-t.sin()];let fo=(7570.+5500.)/21.3;add(&mut f,&h,n.map(|v|v*fo));add(&mut f,&disc,n.map(|v|-v*fo));torque(&mut f,-5500.);"100 N slanting forward, nod motor at 5.5 Nm, on the stop"}};
  for i in 0..nn{if fix[i]{for m in 0..3{f[3*i+m]=0.}}}
  let f0:f64=f.iter().map(|v|v*v).sum::<f64>().sqrt();let mut x=vec![0.;3*nn];let mut r=f.clone();let mut z:Vec<f64>=r.iter().zip(&dg).map(|(a,b)|a/b).collect();let mut p=z.clone();let mut rz:f64=r.iter().zip(&z).map(|(a,b)|a*b).sum();let mut it=0;
  loop{let q=mul(&p);let al=rz/p.iter().zip(&q).map(|(a,b)|a*b).sum::<f64>();for i in 0..3*nn{x[i]+=al*p[i];r[i]-=al*q[i]}it+=1;if r.iter().map(|v|v*v).sum::<f64>().sqrt()<1e-4*f0||it>6000{break}for i in 0..3*nn{z[i]=r[i]/dg[i]}let n2:f64=r.iter().zip(&z).map(|(a,b)|a*b).sum();let b=n2/rz;rz=n2;for i in 0..3*nn{p[i]=z[i]+b*p[i]}}
  let b0=bm([0.;3]);let mut st:Vec<(f64,V)>=vec![];for(k,e)in el.iter().enumerate(){if ek[k]!=1{continue}let mut u=[0.;33];for q in 0..8{for m in 0..3{u[3*q+m]=x[3*e[q] as usize+m]}}for i in 24..33{u[i]=(0..i).map(|j|rec[i][j]*u[j]).sum()}let ep:[f64;6]=std::array::from_fn(|i|(0..33).map(|j|b0[i][j]*u[j]).sum());let s:[f64;6]=std::array::from_fn(|i|(0..6).map(|j|d[i][j]*ep[j]).sum());st.push(((0.5*((s[0]-s[1]).powi(2)+(s[1]-s[2]).powi(2)+(s[2]-s[0]).powi(2))+3.*(s[3]*s[3]+s[4]*s[4]+s[5]*s[5])).sqrt(),ec[k]))}
  st.sort_by(|a,b|b.0.total_cmp(&a.0));let mv=x.chunks(3).map(|v|(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt()).fold(0.,f64::max);
  // three separate worst places
  let mut w:Vec<(f64,V)>=vec![];for s in &st{if w.iter().all(|q|(0..3).map(|m|(q.1[m]-s.1[m]).powi(2)).sum::<f64>()>36.){w.push(*s);if w.len()==3{break}}}
  println!("{name}: {:.0} MPa, reserve {:.1} on 276; {:.0} MPa is passed by only 1 mm3; moves {mv:.2}; {it} steps\n    {}",st[0].0,276./st[0].0,st[(1./(h*h*h)) as usize].0,w.iter().map(|q|format!("{:.0} at ({:.0},{:.0},{:.0})",q.0,q.1[0],q.1[1],q.1[2])).collect::<Vec<_>>().join("  "))}}
