// Point-by-point check of an exported chuk part against the drawing's numbers, written separately from the drawing. check arm-rs00|arm-el05|plate file.stl [step 0.2]
type P=[f64;3];
fn ang(p:P)->f64{p[1].atan2(p[0]).to_degrees()}
fn inside(a:f64,a0:f64,a1:f64)->bool{(a-a0).rem_euclid(360.)<=a1-a0}
fn hole(p:P,r:f64,a:f64,rr:f64,z0:f64,z1:f64)->bool{let a=a.to_radians();(p[0]-r*a.cos()).hypot(p[1]-r*a.sin())<=rr&&p[2]>=z0&&p[2]<=z1}
fn arm(p:P,el:bool)->bool{let p=[p[0],-p[1],p[2]];let[x,y,z]=p;let r=x.hypot(y);let a=ang(p);let bot=if el&&r<=16.{-0.8}else{0.};if r>31.||z<bot||z>15.5{return false}
 // the two flats: 12 wide at 180, 7 wide at 20
 if -x>(31f64*31.-36.).sqrt(){return false}
 if z>=9.5&&r<=24.6{return false}
 if r<=28.4&&z>=9.5{let gap=inside(a,280.,360.)||inside(a,68.,120.)||inside(a,188.,240.);if gap{return false}
  if z<=13.1&&(inside(a,0.,41.)||inside(a,120.,161.)||inside(a,240.,280.)){return false}
  if z<=13.7&&r<=28.2&&(0..3).any(|k|inside(a,120.*k as f64+4.,120.*k as f64+36.)){return false}}
 if r<=8.02&&z>=8.{return false}
 for k in 0..6{let t=60.*k as f64;if el{if hole(p,12.,t,2.25,-1.,9.5)||hole(p,12.,t,3.6,2.8,9.5){return false}}else if hole(p,13.5,t,1.7,0.,9.5)||hole(p,13.5,t,3.,3.4,9.5){return false}}
 if el&&(0..3).any(|k|hole(p,8.85,30.+120.*k as f64,2.05,-1.,2.5)){return false}
 for k in 0..5{let t=90.+60.*k as f64;if hole(p,18.5,t,1.,4.5,9.5)||hole(p,21.5,t,1.,4.5,9.5)||hole(p,18.5,t,0.7,1.,4.5)||hole(p,21.5,t,0.7,1.,4.5){return false}}
 if z<=2.2&&(r>=16.8&&r<=23.2&&inside(a,32.,350.)||x<= -18.&&y.abs()<=4.5){return false}
 if hole(p,21.5,20.,2.55,1.,9.5)||hole(p,27.,20.,1.025,0.,4.5){return false}
 let(s,c)=20f64.to_radians().sin_cos();!(x*c+y*s>=21.5&&x*c+y*s<=32.5&&(-x*s+y*c).hypot(z-5.23)<=2.05)}
fn plate(p:P)->bool{let p=[p[0],-p[1],p[2]];let r=p[0].hypot(p[1]);let a=ang(p);let z=p[2];if hole(p,21.5,-20.,2.55,4.4,8.){return false}
 r<=24.&&z>=0.&&z<=7.||r<=8.&&z>=5.&&z<=8.4||r<=28.1&&r>=22.&&z>=4.15&&z<=6.8&&(inside(a,-40.,20.)||inside(a,200.,240.)||inside(a,80.,120.))}
fn main(){let a:Vec<String>=std::env::args().collect();let what=a[1].clone();let design=|p:P|match what.as_str(){"arm-rs00"=>arm(p,false),"arm-el05"=>arm(p,true),"plate"=>plate(p),_=>panic!("which part?")};
 let h:f64=a.get(3).map(|s|s.parse().unwrap()).unwrap_or(0.2);let b=std::fs::read(&a[2]).unwrap();let n=u32::from_le_bytes(b[80..84].try_into().unwrap()) as usize;assert_eq!(b.len(),84+50*n);
 let t:Vec<[P;3]>=(0..n).map(|i|std::array::from_fn(|j|std::array::from_fn(|k|{let o=84+50*i+12+12*j+4*k;f32::from_le_bytes(b[o..o+4].try_into().unwrap()) as f64}))).collect();
 let q=|p:P|p.map(|v|(v*1e4).round() as i64);let mut e=std::collections::HashMap::new();for t in &t{for k in 0..3{*e.entry((q(t[k]),q(t[(k+1)%3]))).or_insert(0i32)+=1;*e.entry((q(t[(k+1)%3]),q(t[k]))).or_insert(0)-=1}}let open=e.values().filter(|v|**v!=0).count()/2;
 let lo:P=std::array::from_fn(|k|t.iter().flatten().map(|p|p[k]).fold(9e9,f64::min));let hi:P=std::array::from_fn(|k|t.iter().flatten().map(|p|p[k]).fold(-9e9,f64::max));println!("{what}: {n} triangles, {open} open edges, box {lo:.2?} .. {hi:.2?}");
 // within 0.08 of the drawing's surface a difference is only the rounding of circles
 let near=|p:P|{let d=design(p);for i in 0..27{if i==13{continue}let v=[(i%3) as f64-1.,(i/3%3) as f64-1.,(i/9) as f64-1.];let l=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();if design(std::array::from_fn(|j|p[j]+0.08*v[j]/l))!=d{return true}}false};
 let mut bins=std::collections::HashMap::<(i64,i64),Vec<usize>>::new();for(i,t)in t.iter().enumerate(){let c=|k:usize,f:fn(f64,f64)->f64,s:f64|t.iter().map(|p|p[k]).fold(s,f).floor() as i64;for x in c(0,f64::min,9e9)..=c(0,f64::max,-9e9){for y in c(1,f64::min,9e9)..=c(1,f64::max,-9e9){bins.entry((x,y)).or_default().push(i)}}}
 let m=(64./h) as i64;let mz=(17.6/h) as i64;let mut hit=0u64;let(mut pts,mut solid,mut miss,mut extra)=(0u64,0u64,vec![],vec![]);for i in 0..m{for j in 0..m{let(x,y)=(-32.+h*i as f64+0.01237,-32.+h*j as f64+0.00713);let mut z=vec![];if let Some(b)=bins.get(&(x.floor() as i64,y.floor() as i64)){for &i in b{let t=&t[i];let s=|a:P,b:P|(b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]);let w=[s(t[1],t[2]),s(t[2],t[0]),s(t[0],t[1])];if w.iter().all(|v|*v>0.)||w.iter().all(|v|*v<0.){let q=w[0]+w[1]+w[2];z.push((w[0]*t[0][2]+w[1]*t[1][2]+w[2]*t[2][2])/q)}}}
  for k in 0..mz{let p=[x,y,-1.17+h*k as f64];let me=z.iter().filter(|v|**v>p[2]).count()%2==1;let d=design(p);if me&&what=="arm-el05"{
   // the EL05 itself, from RobStride's 3D file: disc's face at z -0.8, fixed front from r 18 level with it, three pins 4 across on 17.7, 3 proud
   let r=x.hypot(y);if p[2]< -0.8-0.02||r>=17.5&&p[2]< -0.02||(0..3).any(|k|hole([x,-y,p[2]],8.85,30.+120.*k as f64,2.0,-0.8,2.2)){hit+=1}}pts+=1;solid+=d as u64;if me!=d&&!near(p){if d{miss.push(p)}else{extra.push(p)}}}}}
 let ok=hit==0&&open==0&&miss.is_empty()&&extra.is_empty();println!("{pts} points: missing {} ({:.2} mm3), too much {} ({:.2} mm3), drawn volume {:.0} mm3: {}",miss.len(),miss.len() as f64*h*h*h,extra.len(),extra.len() as f64*h*h*h,solid as f64*h*h*h,if ok{"PASS"}else{"FAIL"});
 for(n,v)in[("missing",&miss),("too much",&extra)]{for p in v.iter().step_by((v.len()/6).max(1)).take(6){println!("  {n} at {p:.2?}, r {:.1}, {:.0} deg",p[0].hypot(p[1]),ang(*p))}}if what=="arm-el05"{println!("  points inside the motor: {hit}")}std::process::exit(!ok as i32)}
