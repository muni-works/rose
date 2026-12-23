// room for a stiffer edge beside the seam, by angle about (y 0, z 92), looking along x: how deep from the outside a rib may reach with 1.2 kept to board and frame.
// "slides": also what passes while the halves slide on along x (rear half: everything in front of the rib's back; front half: everything behind its front)
// writes the outlines of the ribs: 1.8 kept to board and frame, at most 9 deep (12 at the top, under the catch). Where that leaves less than 3 there is no rib, the outline stays in the wall
// args: board.txt left.stl right.stl rib.loon
fn main(){setup();let a:Vec<String>=std::env::args().collect();let mut o:Vec<P>=std::fs::read_to_string(&a[1]).unwrap().lines().map(|l|{let v:Vec<f64>=l.split(' ').map(|x|x.parse().unwrap()).collect();[v[0],v[1],v[2]]}).collect();
 for f in &a[2..4]{let b=std::fs::read(f).unwrap();for t in 0..(b.len()-84)/50{let v:Vec<P>=(0..3).map(|q|std::array::from_fn(|k|{let o=84+50*t+12+12*q+4*k;f32::from_le_bytes(b[o..o+4].try_into().unwrap()) as f64})).collect();let l=(0..3).map(|q|len(add(v[q],v[(q+1)%3],-1.))).fold(0.,f64::max);let m=(l/0.7).ceil().max(1.) as usize;for x in 0..=m{for y in 0..=m-x{o.push(std::array::from_fn(|k|v[0][k]+(v[1][k]-v[0][k])*x as f64/m as f64+(v[2][k]-v[0][k])*y as f64/m as f64))}}}}
 // rear rib x 4..12, front rib x 19.4..27; the halves slide off backwards and forwards
 let sets:[(&str,f64,fn(f64)->bool);4]=[("rear",8.,|x|x>2.8&&x<13.2),("rear slides",8.,|x|x< 13.2),("front",22.,|x|x>18.2&&x<28.2),("front slides",22.,|x|x>18.2)];
 print!("angle");for s in &sets{print!(" | {}",s.0)}println!();let mut r=vec![[15f64;4];120];let mut seen=std::collections::HashSet::new();
 for p in &o{for(j,s)in sets.iter().enumerate(){if !s.2(p[0]){continue}if !seen.insert((j,(p[1]*3.).round() as i32,(p[2]*3.).round() as i32)){continue}let d=-sk([s.1,p[1],p[2]])-1.2;if d>14.{continue}let t=(p[2]-92.).atan2(p[1]).to_degrees();let w=(2.2/p[1].hypot(p[2]-92.)).to_degrees();for i in 0..120{let mut e=(i as f64*3.-t).rem_euclid(360.);if e>180.{e=360.-e}if e<=w+1.5{r[i][j]=r[i][j].min(d)}}}}
 for i in (0..120).step_by(2){if (i*3)>225&&(i*3)<315{continue}println!("{:>3} | {}",i*3,r[i].iter().map(|v|format!("{v:.1}")).collect::<Vec<_>>().join(" | "))}
 let mut out="; written by ribroom.rs: how far in the stiff edges beside the seam reach, looking along x, 3 degrees apart\n".to_string();
 for(nm,js,x)in[("RIB_REAR",[0,1],8.),("RIB_FRONT",[2,3],22.)]{
  let cap=|i:usize|{let a=i as f64*3.;if a>219.&&a<321.{1.4}else if nm=="RIB_REAR"{9.+3.*(1.-((a-97.).abs()-15.).max(0.)/9.).max(0.)}else{9.}};
  let d0:Vec<f64>=(0..120).map(|i|(-1..=1i32).map(|k|{let q=r[(i+k).rem_euclid(120) as usize];q[js[0]].min(q[js[1]])}).fold(99.,f64::min)-0.6).enumerate().map(|(i,v)|v.min(cap(i))).collect();
  let mut d=d0.clone();for _ in 0..3{d=(0..120usize).map(|i|((d[(i+119)%120]+d[i]+d[(i+1)%120])/3.).min(d0[i])).collect()}
  let d:Vec<f64>=d.iter().map(|&v|if v<3.{1.4}else{v}).collect();
  println!("{nm} {}",d.iter().enumerate().step_by(2).map(|(i,v)|format!("{}:{v:.1}",i*3)).collect::<Vec<_>>().join(" "));
  out+=&format!("[pub let {nm} #[");for i in 0..120{let t=i as f64/120.*std::f64::consts::TAU;let(mut a,mut b)=(0.,75.);for _ in 0..50{let m=(a+b)/2.;if sk([x,m*t.cos(),92.+m*t.sin()])+d[i]<0.{a=m}else{b=m}}out+=&format!("{}{:.3} {:.3}",if i>0{" "}else{""},a*t.cos(),92.+a*t.sin())}out+="]]\n"}
 std::fs::write(&a[4],out).unwrap()}
