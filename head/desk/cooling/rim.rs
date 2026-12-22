use std::fs;
// ring outline at the base vs the opening: radial distance from the opening corner to the outer surface, per z
fn main(){let src=fs::read_to_string("/tmp/skul-loon/vfit/skul-mini-rings.loon").unwrap();
let r:Vec<(f64,Vec<f64>)>=src.split("\n  #[").skip(1).map(|s|(s.split_whitespace().next().unwrap().parse().unwrap(),s.split("#[").nth(1).unwrap().split(']').next().unwrap().split_whitespace().map(|v|v.parse().unwrap()).collect())).collect();
for z in [33.0f64,34.,36.,38.,40.,44.]{let k=(0..r.len()-1).find(|&k|r[k].0<=z&&r[k+1].0>z).unwrap();let f=(z-r[k].0)/(r[k+1].0-r[k].0);let m:Vec<f64>=(0..192).map(|q|r[k].1[q]*(1.-f)+r[k+1].1[q]*f).collect();
let d=|x:f64,y:f64|->f64{let n=96;let mut b=1e9f64;let mut inside=false;for i in 0..n{let j=(i+1)%n;let(ax,ay,bx,by)=(m[2*i],m[2*i+1],m[2*j],m[2*j+1]);let(ex,ey)=(bx-ax,by-ay);let l=ex*ex+ey*ey;let t=if l<1e-12{0.}else{(((x-ax)*ex+(y-ay)*ey)/l).clamp(0.,1.)};b=b.min((x-ax-t*ex).hypot(y-ay-t*ey));if (ay>y)!=(by>y)&&x<(bx-ax)*(y-ay)/(by-ay)+ax{inside=!inside}}if inside{b}else{-b}};
print!("z {z}: ");for (x,y) in [(-59.9,24.1),(-59.9,25.0),(-59.9,25.6),(-60.5,25.0),(-61.0,25.2),(-59.9,0.0),(-24.7,44.7),(16.1,36.6)]{print!(" ({x},{y}) {:.2}",d(x,y))}println!()}}
