// tilted pro shell against gryp's fixed collar (r 39 about x 4), exact on triangle samples
use std::fs;
fn main(){let a:Vec<String>=std::env::args().collect();let b=fs::read(&a[1]).unwrap();let n=(b.len()-84)/50;let mut p:Vec<[f64;3]>=vec![];
for i in 0..n{let o=84+i*50+12;let f=|k:usize|f32::from_le_bytes(b[o+k*4..o+k*4+4].try_into().unwrap()) as f64;let t=[[f(0),f(1),f(2)],[f(3),f(4),f(5)],[f(6),f(7),f(8)]];let e=|a:[f64;3],b:[f64;3]|((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt();let m=e(t[0],t[1]).max(e(t[1],t[2])).max(e(t[2],t[0]));let k=(m/0.6).ceil().max(1.) as usize;for u in 0..=k{for v in 0..=k-u{let(x,y)=(u as f64/k as f64,v as f64/k as f64);p.push(std::array::from_fn(|j|t[0][j]+x*(t[1][j]-t[0][j])+y*(t[2][j]-t[0][j])))}}}
println!("{} points",p.len());
for (name,prof) in [("r39 top z10",vec![(39.0,10.0)]),("r39 top z0",vec![(39.0,0.0)]),("option 3: r42, r46 at z14",vec![(42.0,0.0),(46.0,14.0)])]{for deg in [-20.0f64,0.,20.,35.,40.,45.]{let(s,c)=deg.to_radians().sin_cos();let zax=if name.starts_with("option"){-1.0}else{63.0};let mut m=(1e9,[0.;3]);let mut low=1e9f64;
for q in &p{let(x,z)=(q[0]-4.,q[2]-zax);let w=[x*c+z*s,q[1],-x*s+z*c+zax];low=low.min(w[2]);let r=w[0].hypot(w[1]);for &(cr,ct) in &prof{let(dr,dz)=(r-cr,w[2]-ct);let d=if dr>0.&&dz>0.{dr.hypot(dz)}else{dr.max(dz)};if d<m.0{m=(d,*q)}}}
println!("{name}, tilt {deg}: clearance {:.2} at head point {:.1?}, lowest z {low:.1}",m.0,m.1)}}}
