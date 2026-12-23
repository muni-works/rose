// Which contact touches which pad while a tool turns in and out? Only from exported shapes: no angle, name or sign is taken from the drawings.
// mate arm.stl tool.stl pads.stl [side_play mm] [twist deg] [tip radius mm]
// Arm half: face up as exported. Tool: turned over as a rigid body (y->-y, z->-z), so the faces meet. All angles printed are counterclockwise seen from above the arm half.
type T=[[f64;3];3];
const S:f64=0.1;const M:usize=700;const O:f64=-34.96;
fn load(f:&str)->Vec<T>{let b=std::fs::read(f).expect(f);let n=u32::from_le_bytes(b[80..84].try_into().unwrap()) as usize;(0..n).map(|i|std::array::from_fn(|j|std::array::from_fn(|k|{let o=84+50*i+12+12*j+4*k;f32::from_le_bytes(b[o..o+4].try_into().unwrap()) as f64}))).collect()}
fn over(t:&[T])->Vec<T>{t.iter().map(|q|{let p=q.map(|p|[p[0],-p[1],-p[2]]);p}).collect()}
// per grid point the sorted heights where the surface is crossed
fn cols(t:&[T])->Vec<Vec<f32>>{let mut g=vec![vec![];M*M];for q in t{let lo=|k:usize|q.iter().map(|p|p[k]).fold(9e9,f64::min);let hi=|k:usize|q.iter().map(|p|p[k]).fold(-9e9,f64::max);
 let r=|v:f64|(((v-O)/S).max(0.) as usize).min(M-1);for i in r(lo(0))..=r(hi(0)+S){for j in r(lo(1))..=r(hi(1)+S){let(x,y)=(O+S*i as f64+0.00137,O+S*j as f64+0.00271);let f=|a:[f64;3],b:[f64;3]|(b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]);let w=[f(q[1],q[2]),f(q[2],q[0]),f(q[0],q[1])];if w.iter().all(|v|*v>0.)||w.iter().all(|v|*v<0.){let d=w[0]+w[1]+w[2];g[i*M+j].push(((w[0]*q[0][2]+w[1]*q[1][2]+w[2]*q[2][2])/d) as f32)}}}}
 for c in &mut g{c.sort_by(|a,b|a.partial_cmp(b).unwrap());let mut d:Vec<f32>=vec![];for v in c.iter(){d.push(*v)}*c=d}g}
fn at(g:&Vec<Vec<f32>>,x:f64,y:f64)->Option<&Vec<f32>>{let i=((x-O)/S).round();let j=((y-O)/S).round();if i<0.||j<0.||i>=M as f64||j>=M as f64{None}else{Some(&g[i as usize*M+j as usize])}}
fn solid(c:&[f32],z:f64)->bool{c.iter().filter(|v|(**v as f64)<z).count()%2==1}
// connected patches where f is true: (r, angle, area, points)
fn patches(f:&dyn Fn(usize)->bool)->Vec<(f64,f64,f64,Vec<[f64;2]>)>{let mut seen=vec![false;M*M];let mut out=vec![];for s in 0..M*M{if seen[s]||!f(s){continue}let mut st=vec![s];seen[s]=true;let mut c=vec![];while let Some(p)=st.pop(){c.push([O+S*(p/M) as f64,O+S*(p%M) as f64]);let(i,j)=(p/M,p%M);if i==0||j==0||i==M-1||j==M-1{continue}for q in[p-1,p+1,p-M,p+M]{if !seen[q]&&f(q){seen[q]=true;st.push(q)}}}
 if c.len()<30{continue}let k=c.len() as f64;let x=c.iter().map(|p|p[0]).sum::<f64>()/k;let y=c.iter().map(|p|p[1]).sum::<f64>()/k;out.push((x.hypot(y),y.atan2(x).to_degrees().rem_euclid(360.),k*S*S,c))}out}
fn main(){let a:Vec<String>=std::env::args().collect();let num=|i:usize,d:f64|a.get(i).map(|v|v.parse::<f64>().unwrap()).unwrap_or(d);let(side,twist,tip)=(num(4,0.),num(5,0.),num(6,0.4));
 let arm=load(&a[1]);let tool=over(&load(&a[2]));let pads=over(&load(&a[3]));
 // face heights: the biggest flat area facing up on the arm half inside r 24, and facing down on the turned tool
 let face=|t:&[T],up:bool|{let mut h=std::collections::HashMap::new();for q in t{let n=(q[1][0]-q[0][0])*(q[2][1]-q[0][1])-(q[1][1]-q[0][1])*(q[2][0]-q[0][0]);if q.iter().all(|p|p[0].hypot(p[1])<24.3)&&(q[0][2]-q[1][2]).abs()<1e-4&&(q[0][2]-q[2][2]).abs()<1e-4&&(n>0.)==up{*h.entry((q[0][2]*100.).round() as i64).or_insert(0.)+=n.abs()/2.}}h.into_iter().max_by(|a:&(i64,f64),b|a.1.partial_cmp(&b.1).unwrap()).unwrap()};
 let(fa,aa)=face(&arm,true);let(ft,at_)=face(&tool,false);let(fa,ft)=(fa as f64/100.,ft as f64/100.);println!("arm half's face z {fa} ({aa:.0} mm2), tool's face z {ft} ({at_:.0} mm2) after turning it over");
 let ga=cols(&arm);let gt=cols(&tool);let gp=cols(&pads);
 // contacts: round holes of 2 across in the arm half's face; latch: the 5 across one
 let holes=patches(&|p|{let(x,y)=(O+S*(p/M) as f64,O+S*(p%M) as f64);let r=x.hypot(y);r<24.3&&r>15.&&!solid(&ga[p],fa-1.0)});
 let mut con:Vec<(f64,f64)>=holes.iter().filter(|h|h.2>2.&&h.2<4.5).map(|h|(h.1,h.0)).collect();con.sort_by(|a,b|a.partial_cmp(b).unwrap());
 let la=holes.iter().find(|h|h.2>14.&&h.2<27.&&h.3.iter().all(|q|(q[0]-h.0*h.1.to_radians().cos()).hypot(q[1]-h.0*h.1.to_radians().sin())<2.9)).map(|h|(h.1,h.0)).expect("latch hole in arm half");
 let lt=patches(&|p|{let(x,y)=(O+S*(p/M) as f64,O+S*(p%M) as f64);let r=x.hypot(y);r<23.8&&r>19.&&!solid(&gt[p],ft+1.9)&&!solid(&gt[p],ft+1.7)});let lt=lt.iter().find(|h|h.2>14.&&h.2<27.&&h.3.iter().all(|q|(q[0]-h.0*h.1.to_radians().cos()).hypot(q[1]-h.0*h.1.to_radians().sin())<2.9)&&(h.0-la.1).abs()<0.3).map(|h|(h.1,h.0)).expect("latch hole in tool");
 let pd=patches(&|p|!gp[p].is_empty());
 println!("contacts found {}, latch hole arm half {:.1} deg r {:.1}, tool {:.1} deg r {:.1}, pads {}",con.len(),la.0,la.1,lt.0,lt.1,pd.len());
 let lock=(la.0-lt.0).rem_euclid(360.);
 // names from the shapes: the pad with the longest turn is ground, the shortest is enable, on one angle; the others follow from ground going away from the latch
 let len=|p:&(f64,f64,f64,Vec<[f64;2]>)|{let b=p.1;let d:Vec<f64>=p.3.iter().map(|q|(q[1].atan2(q[0]).to_degrees()-b+540.).rem_euclid(360.)-180.).collect();(d.iter().fold(9e9,|a:f64,b|a.min(*b)),d.iter().fold(-9e9,|a:f64,b|a.max(*b)))};
 let touches=|k:usize,th:f64,dx:f64,dy:f64,tip:f64|->Option<usize>{let(a,r)=(con[k].0.to_radians(),con[k].1);let(x,y)=(r*a.cos()-dx,r*a.sin()-dy);let(s,c)=(-th).to_radians().sin_cos();let(x,y)=(x*c-y*s,x*s+y*c);let mut best=None;let mut bd=tip;for(i,p)in pd.iter().enumerate(){for q in &p.3{let d=(q[0]-x).hypot(q[1]-y);if d<bd{bd=d;best=Some(i)}}}best};
 let padat:Vec<Option<usize>>=(0..con.len()).map(|k|touches(k,lock,0.,0.,0.4)).collect();
 let g=(0..con.len()).filter(|k|padat[*k].is_some()).max_by(|a,b|{let l=|k:usize|{let(u,v)=len(&pd[padat[k].unwrap()]);v-u};l(*a).partial_cmp(&l(*b)).unwrap()}).unwrap();
 let away=if (la.0-con[g].0+540.).rem_euclid(360.)-180.>0.{-1.}else{1.};
 let inner=con.iter().map(|c|c.1).fold(9e9,f64::min)+1.5;
 let nm=|k:usize|->String{let s=(((con[k].0-con[g].0)*away).rem_euclid(360.)/60.).round() as usize%6;let i=con[k].1<inner;["GND/EN","48V/MOT_A","CANH/CANL","T1N/T1P","STOP/MOT_B","?"][s].split('/').nth(if i{0}else{1}).unwrap_or("?").to_string()};
 for k in 0..con.len(){println!("  contact {:8} at {:5.1} deg r {:.1}, its pad {}",nm(k),con[k].0,con[k].1,padat[k].map(|p|{let(u,v)=len(&pd[p]);format!("{:.0} deg of turn, r {:.1}",v-u,pd[p].0)}).unwrap_or("NONE at lock".into()))}
 let pn=|p:usize|(0..con.len()).find(|k|padat[*k]==Some(p)).map(|k|nm(k)).unwrap_or(format!("pad{p}"));
 if let Ok(out)=std::env::var("PDF"){pdf(&out,&std::env::var("TITLE").unwrap_or_default(),&ga,&gt,&gp,fa,ft,lock,&con.iter().enumerate().map(|(k,c)|(c.0,c.1,nm(k))).collect::<Vec<_>>(),&pd.iter().enumerate().map(|(i,p)|{let(u,v)=len(p);(p.1+u,p.1+v,p.0,pn(i))}).collect::<Vec<_>>(),la.0)}
 // where can the tool go straight down? tool's lowest point over the arm half's highest point
 let pts:Vec<(f64,f64,&Vec<f32>)>=(0..M*M).step_by(3).filter(|p|!gt[*p].is_empty()).map(|p|(O+S*(p/M) as f64,O+S*(p%M) as f64,&gt[p])).collect();
 let dz=fa-ft;
 let clash=|th:f64,down:bool|->usize{let(s,c)=th.to_radians().sin_cos();pts.iter().filter(|(x,y,t)|{if let Some(h)=at(&ga,x*c-y*s,x*s+y*c){if h.is_empty(){return false}if down{return (*h.last().unwrap() as f64)>t[0] as f64+dz+0.12}
   let mut z=t[0] as f64+dz+0.12;let e=*t.last().unwrap() as f64+dz-0.12;while z<e{if solid(t,z-dz)&&solid(h,z){return true}z+=0.2}}false}).count()};
 let ok:Vec<bool>=(0..360).map(|d|clash(d as f64,true)<=12).collect();
 let mut ent=vec![];let mut d=0;while d<360{if ok[d]&&!ok[(d+359)%360]{let mut e=d;while ok[(e+1)%360]{e+=1}ent.push((d,e))}d+=1}
if std::env::var("V").is_ok(){for d in (0..360).step_by(5){print!("{d}:{} ",clash(d as f64,true))}println!()}
 println!("goes straight down at: {}  | locks at {lock:.1}",ent.iter().map(|(a,b)|format!("{a}..{b}")).collect::<Vec<_>>().join(", "));
 let play:Vec<(f64,f64,f64)>=if side==0.&&twist==0.{vec![(0.,0.,0.)]}else{(0..8).flat_map(|k|{let a=(45*k) as f64;[-1.,1.].map(|t|(side*a.to_radians().cos(),side*a.to_radians().sin(),t*twist))}).collect()};
 for(e0,e1)in &ent{let mid=(*e0 as f64+*e1 as f64)/2.;for dir in[1.,-1.]{let mut th=mid;let mut last=vec![];let mut line=vec![];let mut n=0;let mut badv=std::collections::BTreeSet::new();
   while n<130&&clash(th,false)<=25{let mut v:Vec<String>=vec![];for k in 0..con.len(){let mut s=std::collections::BTreeSet::new();for(dx,dy,t)in &play{if let Some(p)=touches(k,th+t,*dx,*dy,tip){s.insert(p);}}
      for p in s{let(x,y)=(nm(k),pn(p));if x!=y{badv.insert(format!("{x} on {y}"));}v.push(if x==y{x}else{format!("{x} ON {y}")})}}
     if v!=last{line.push(format!("{:+.0}: {}",(th-mid)*dir,if v.is_empty(){"-".into()}else{v.join(" ")}));last=v}th+=dir;n+=1}
   let l=(lock-mid)*dir;let l=l.rem_euclid(360.);println!("put in at {mid:.0}, turned {}: free for {} deg, {}",if dir>0.{"counterclockwise"}else{"clockwise"},n-1,if l<=n as f64+1.{format!("lock after {l:.1}")}else{"no lock on the way".into()});
   if n>2{for x in line{println!("     {x}")}}println!("   wrong pairs: {}",if badv.is_empty(){"none".into()}else{badv.into_iter().collect::<Vec<_>>().join(", ")})}}
 // Along the axis: gap between the lug's far side and the claw, less the spring lying flat (it cannot get thinner). Below 0 the tool jams.
 // LEAF spring thickness, ARCH how far the formed spring stands up when free, TOL tolerance of the whole stack, DISC,BACK radius of the tool's body right behind its plate and the plate's height over its rest face
 let env=|n:&str,d:f64|std::env::var(n).ok().and_then(|v|v.parse().ok()).unwrap_or(d);let(leaf,arch,tol,disc)=(env("LEAF",0.75),env("ARCH",0.6),env("TOL",0.13),env("DISC",0.));
 let back=gt.iter().enumerate().filter(|(p,c)|{let(x,y)=(O+S*(p/M) as f64,O+S*(p%M) as f64);x.hypot(y)<23.&&!c.is_empty()}).map(|(_,c)|*c.last().unwrap() as f64).fold(-9e9,f64::max)+dz;
 let gap=|th:f64|->(f64,usize){let(s,c)=th.to_radians().sin_cos();let(mut g,mut n)=(9e9f64,0);for p in 0..M*M{let(x,y)=(O+S*(p/M) as f64,O+S*(p%M) as f64);let r=x.hypot(y);if gt[p].is_empty()||r<24.9||r>27.8{continue}
   if let Some(h)=at(&ga,x*c-y*s,x*s+y*c){if let Some(cl)=h.iter().map(|v|*v as f64).find(|v|*v>fa+1.){let far=gt[p].iter().map(|v|*v as f64+dz).filter(|v|*v<cl+3.).fold(-9e9,f64::max);g=g.min(cl-far);n+=1}}}(g,n)};
 let(g,n)=gap(lock);let c=g-leaf;println!("along the axis, locked: lug to claw {g:.2} ({n} points), less the flat spring {leaf}: {c:.2} left to a jam, {:.2} to {:.2} with tolerance {tol}, {:.2} at worst with a lug 0.2 too thick",c-tol,c+tol,c-0.2);
 for(w,c)in[("nominal",c),("tightest",c-tol),("loosest",c+tol)]{let d=arch-c;println!("   {w:8}: spring (stands up {arch}) pressed {d:.2}, about {:.0} to {:.0} N each{}; tool can be pulled off the face by {:.2}",d.max(0.)*315.,d.max(0.)*504.,if d<=0.{", TOOL IS LOOSE"}else if c<0.{", JAMS"}else{""},c.max(0.))}
 let mut worst=(9e9,0.);let mut a=lock-46.;while a<=lock+46.{let(q,n)=gap(a);if n>0&&q<worst.0{worst=(q,a)}a+=1.}println!("   on the way (46 each side of the lock): least lug to claw {:.2}, {:.0} from the lock",worst.0,worst.1-lock);
 let top=ga.iter().enumerate().filter(|(p,c)|{let(x,y)=(O+S*(p/M) as f64,O+S*(p%M) as f64);let r=x.hypot(y);r>24.&&r<disc.max(24.)&&!c.is_empty()}).map(|(_,c)|*c.last().unwrap() as f64).fold(-9e9,f64::max);
 if disc>0.{println!("behind the plate: tool's body r {disc} starts {:.2} over the face, arm half's claws reach {:.2}: {:.2} left{}",back-fa,top-fa,back-top,if back<top{", THEY COLLIDE, the tool never seats"}else{""})}
}
fn hue(n:&str)->[u8;3]{match n{"GND"=>[70,70,70],"EN"=>[230,180,0],"48V"=>[215,35,35],"MOT_A"|"MOT_B"=>[240,130,50],"CANH"|"CANL"=>[40,95,205],"T1N"|"T1P"=>[30,150,90],_=>[140,70,170]}}
fn head(n:&str)->&str{match n{"GND"=>"ground","EN"=>"seated","48V"=>"motor +","CANH"|"CANL"=>"USB","T1N"|"T1P"=>"computer +","STOP"=>"ground 2",_=>"empty"}}
// two A4 pages 1:1, from the exported shapes
fn pdf(out:&str,title:&str,ga:&Vec<Vec<f32>>,gt:&Vec<Vec<f32>>,gp:&Vec<Vec<f32>>,fa:f64,ft:f64,lock:f64,con:&[(f64,f64,String)],pads:&[(f64,f64,f64,String)],latch:f64){
 let k=72./25.4;let W=640usize;let half=32.;// picture 64 x 64 mm, 10 points a mm
 let near=|x:f64,y:f64|->Option<&str>{let a=y.atan2(x).to_degrees();let r=x.hypot(y);pads.iter().filter(|p|(r-if p.2>20.{21.5}else{18.5}).abs()<1.2).find(|p|(a-p.0+1.).rem_euclid(360.)<=p.1-p.0+2.).map(|p|p.3.as_str())};
 // view 0: arm half's face. 1: tool's face, as you look at it. 2: tool seen through from its back, turned to the lock
 let img=|v:u8|->Vec<u8>{let mut o=vec![];for j in 0..W{for i in 0..W{let x=-half+(i as f64+0.5)*0.1;let y=half-(j as f64+0.5)*0.1;let dot=con.iter().find(|c|(c.1*c.0.to_radians().cos()-x).hypot(c.1*c.0.to_radians().sin()-y)<1.0);let c:[u8;3]=if v==0&&dot.is_some(){hue(&dot.unwrap().2)}else if v==0{match at(ga,x,y){Some(h) if !h.is_empty()=>{let t=*h.last().unwrap() as f64;if t>fa+1.{[185,190,198]}else if t>fa-0.05{[238,239,241]}else{[205,212,222]}}_=>[255,255,255]}}
   else{let(px,py)=if v==1{(x,-y)}else{let(s,c)=(-lock).to_radians().sin_cos();(x*c-y*s,x*s+y*c)};if at(gp,px,py).map(|g|!g.is_empty()).unwrap_or(false){near(px,py).map(hue).unwrap_or([0,0,0])}else{match at(gt,px,py){Some(h) if !h.is_empty()=>{let t=h[0] as f64;if t<ft-0.5{[185,190,198]}else if t<ft+0.95{[238,239,241]}else if t<ft+3.{[205,212,222]}else{[222,224,228]}}_=>[255,255,255]}}};o.extend(c)}}o};
 let mut obj:Vec<Vec<u8>>=vec![];let mut page=vec![];
 let text=|s:&mut String,x:f64,y:f64,z:f64,t:&str|{*s+=&format!("BT /F {z} Tf {:.2} {:.2} Td ({}) Tj ET\n",x*k,y*k,t.replace('(',"\\(").replace(')',"\\)"))};
 let mid=|s:&mut String,x:f64,y:f64,z:f64,t:&str|{let w=t.len() as f64*z*0.5/k;*s+=&format!("BT /F {z} Tf {:.2} {:.2} Td ({}) Tj ET\n",(x-w/2.)*k,(y-z*0.35/k)*k,t.replace('(',"\\(").replace(')',"\\)"))};
 let arrow=|s:&mut String,cx:f64,cy:f64,r:f64,a0:f64,a1:f64|{let n=20;*s+="1.4 w 0.1 0.1 0.1 RG 0.1 0.1 0.1 rg\n";for i in 0..=n{let a=(a0+(a1-a0)*i as f64/n as f64).to_radians();*s+=&format!("{:.2} {:.2} {}\n",(cx+r*a.cos())*k,(cy+r*a.sin())*k,if i==0{"m"}else{"l"})}*s+="S\n";let d=(a1-a0).signum();let p=|a:f64,r:f64|((cx+r*a.to_radians().cos())*k,(cy+r*a.to_radians().sin())*k);let(t,u,v)=(p(a1+d*4.5,r),p(a1,r+1.5),p(a1,r-1.5));*s+=&format!("{:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l f\n",t.0,t.1,u.0,u.1,v.0,v.1)};
 for pg in 0..2{let mut s=String::from("0.1 0.1 0.1 rg\n");text(&mut s,15.,280.,14.,title);text(&mut s,15.,274.,9.,"Actual size. Print at 100 percent and check that the ruler is 50 mm. Drawn from the exported part files.");
  let views:&[(u8,f64,f64)]=if pg==0{&[(0,55.,205.),(1,155.,205.)]}else{&[(2,55.,205.)]};
  for(v,cx,cy)in views{s+=&format!("q {:.3} 0 0 {:.3} {:.3} {:.3} cm /I{v} Do Q\n",2.*half*k,2.*half*k,(cx-half)*k,(cy-half)*k);
   mid(&mut s,*cx,cy+50.,11.,["Arm half: the face you look at","Tool: the face you look at","Tool seen through from its back, locked"][*v as usize]);
   let lab:Vec<(f64,f64,&str)>=if *v==0{con.iter().map(|c|(c.0,c.1,c.2.as_str())).collect()}else{pads.iter().map(|p|{let a=(p.0+p.1)/2.;(if *v==1{-a}else{a+lock},if p.2>20.{21.5}else{18.5},p.3.as_str())}).collect()};
   for(a,r,n)in lab{let R=if r>20.{36.5}else{12.8};let(x,y)=(cx+R*a.to_radians().cos(),cy+R*a.to_radians().sin());mid(&mut s,x,y,if r>20.{8.}else{6.5},n)}
   let la=if *v==1{-latch+lock}else{latch};mid(&mut s,cx+36.5*la.to_radians().cos(),cy+36.5*la.to_radians().sin(),8.,"latch");
   if *v>0{// the tool turns clockwise seen from its back (from above), so counterclockwise on its own face
     let d=if *v==1{1.}else{-1.};arrow(&mut s,*cx,*cy,42.5,90.-d*25.,90.+d*20.);mid(&mut s,*cx,cy+45.,8.,"tool turns this way into the lock");}}
  s+="1 w 0 0 0 RG\n";s+=&format!("{:.2} {:.2} m {:.2} {:.2} l S\n",15.*k,145.*k,65.*k,145.*k);for i in 0..=5{let x=15.+10.*i as f64;s+=&format!("{:.2} {:.2} m {:.2} {:.2} l S\n",x*k,145.*k,x*k,(if i%5==0{148.}else{147.})*k)}text(&mut s,67.,144.5,9.,"50 mm");
  let mut y=135.;let lines:Vec<&str>=if pg==0{vec!["The two faces meet like two hands: one of them is seen mirrored. So the names run the other way round on the tool.","Check by eye: cut both out, lay them face to face with the latch holes together, hold them against a light.","Every contact dot then lies on the pad with its own colour. Easier: lay page 2 on the arm half of page 1."]}else{vec!["This is the tool as you see it from above, through its body, when it is locked on the arm half.","Lay this page on page 1 and hold both against a light: latch on latch, every contact dot under its own colour.","Turn this page counterclockwise, that is turning out: seated opens first, ground stays longest."]};
  for l in lines{text(&mut s,15.,y,9.,l);y-=5.}y-=4.;
  if pg==0{text(&mut s,15.,y,10.,"Colours: on an arm tool / on the head");y-=6.;for n in["GND","EN","48V","MOT_A","CANH","T1N","STOP"]{let c=hue(n);s+=&format!("{:.2} {:.2} {:.2} rg {:.2} {:.2} 11 8 re f 0.1 0.1 0.1 rg\n",c[0] as f64/255.,c[1] as f64/255.,c[2] as f64/255.,15.*k,(y-0.4)*k);let t=match n{"GND"=>"GND, closes first / ground","EN"=>"EN, closes last / seated","48V"=>"48V / motor +","MOT_A"=>"MOT_A and MOT_B, small motor / empty","CANH"=>"CANH and CANL / USB","T1N"=>"empty / computer +","_"=>"",_=>"empty / second ground"};text(&mut s,21.,y,9.,t);y-=5.}}
  page.push(s)}
 obj.push(b"<</Type/Catalog/Pages 2 0 R>>".to_vec());obj.push(b"<</Type/Pages/Kids[3 0 R 4 0 R]/Count 2>>".to_vec());
 for p in 0..2{obj.push(format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 595.28 841.89]/Contents {} 0 R/Resources<</Font<</F 7 0 R>>/XObject<</I0 8 0 R/I1 9 0 R/I2 10 0 R>>>>>>",5+p).into_bytes())}
 for p in &page{obj.push(format!("<</Length {}>>stream\n{}endstream",p.len(),p).into_bytes())}
 obj.push(b"<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>".to_vec());
 for v in 0..3u8{let d=img(v);
  // run lengths, so the file stays small
  let mut e=vec![];let mut i=0;while i<d.len(){let mut n=1;while i+n<d.len()&&n<128&&d[i+n]==d[i]{n+=1}if n>1{e.push((257-n) as u8);e.push(d[i]);i+=n}else{let s=i;while i<d.len()&&i-s<128&&(i+1>=d.len()||d[i+1]!=d[i]){i+=1}e.push((i-s-1) as u8);e.extend(&d[s..i])}}e.push(128);
  let mut o=format!("<</Type/XObject/Subtype/Image/Width {W}/Height {W}/ColorSpace/DeviceRGB/BitsPerComponent 8/Filter/RunLengthDecode/Length {}>>stream\n",e.len()).into_bytes();o.extend(e);o.extend(b"\nendstream");obj.push(o)}
 let mut f=b"%PDF-1.4\n".to_vec();let mut x=vec![];for(i,o)in obj.iter().enumerate(){x.push(f.len());f.extend(format!("{} 0 obj\n",i+1).bytes());f.extend(o);f.extend(b"\nendobj\n")}
 let st=f.len();f.extend(format!("xref\n0 {}\n0000000000 65535 f \n",obj.len()+1).bytes());for o in x{f.extend(format!("{o:010} 00000 n \n").bytes())}f.extend(format!("trailer<</Size {}/Root 1 0 R>>\nstartxref\n{st}\n%%EOF\n",obj.len()+1).bytes());std::fs::write(out,f).unwrap()}
