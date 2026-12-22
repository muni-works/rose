use std::convert::TryInto;type P=[f64;3];
fn load(p:&str)->Vec<P>{let b=std::fs::read(p).unwrap();let n=(b.len()-84)/50;let mut v=vec![];for i in 0..n{let o=84+i*50+12;let f=|k:usize|f32::from_le_bytes(b[o+k*4..o+k*4+4].try_into().unwrap()) as f64;let t=[[f(0),f(1),f(2)],[f(3),f(4),f(5)],[f(6),f(7),f(8)]];let e=|a:P,b:P|(0..3).map(|k|(a[k]-b[k]).powi(2)).sum::<f64>().sqrt();let m=e(t[0],t[1]).max(e(t[1],t[2])).max(e(t[2],t[0]));let k=(m/1.0).ceil().max(1.) as usize;for u in 0..=k{for w in 0..=k-u{let(a,c)=(u as f64/k as f64,w as f64/k as f64);v.push(std::array::from_fn(|q|t[0][q]+a*(t[1][q]-t[0][q])+c*(t[2][q]-t[0][q])))}}}v}
fn gap(p:&P,l:&P,h:&P)->f64{(0..3).map(|k|(l[k]-p[k]).max(p[k]-h[k]).max(0.).powi(2)).sum::<f64>().sqrt()}
// pro: free box for the battery plug, my frame (gryp's model + 4 in x). 1.5 mm to shell, 1 mm to everything else
fn main(){let sh:Vec<P>=load("/tmp/skul-loon/r/pro-shell.stl").into_iter().filter(|p|p[2]<150.).collect();
 let boxes_common:Vec<(P,P,&str)>=vec![([-51.2,-28.,68.],[-36.,28.,153.],"board"),([-66.,-22.5,75.5],[-51.2,22.5,145.5],"module"),([-35.5,-36.,52.],[-32.,36.,150.],"bulkhead"),([54.5,-20.,54.],[61.,20.,94.],"speaker"),([16.,-45.,82.],[39.,-21.5,106.],"brake"),([-10.,30.5,45.],[18.,47.,51.5],"foot+"),([-10.,-47.,45.],[18.,-30.5,51.5],"foot-"),([-51.,-5.,50.],[-36.,28.,66.],"neck plug clamp")];
 let bd=|l:&P,h:&P,b:&(P,P,&str)|(0..3).map(|k|(b.0[k]-h[k]).max(l[k]-b.1[k]).max(0.).powi(2)).sum::<f64>().sqrt();
 let cylv=|l:&P,h:&P,x:f64,y:f64,z0:f64,z1:f64|{let d=(x.clamp(l[0],h[0])-x).hypot(y.clamp(l[1],h[1])-y)-10.5;let z=(z0-h[2]).max(l[2]-z1);if z>0.{z.max(d)}else{d}};
 for (pn,loose) in [("loose cells",true),("boxed pack",false)]{for side in [1.0f64,-1.]{let mut best:Vec<(f64,P,P)>=vec![];
  for (w,d,h) in [(22.0f64,14.0f64,45.0f64),(18.,12.,45.),(14.,22.,45.),(12.,18.,45.),(45.,14.,22.),(45.,12.,18.),(45.,18.,12.)]{let mut x=-60.0f64;while x+w<55.{let mut y=0.0f64;while y+d<64.{let mut z=49.0f64;while z+h<130.{let(l,u)=if side>0.{([x,y,z],[x+w,y+d,z+h])}else{([x,-y-d,z],[x+w,-y,z+h])};
   let mut ok=boxes_common.iter().all(|b|bd(&l,&u,b)>=1.);
   // tilt parts sweep: r 38 about the tilt axis (x 4, z 63) for |y| < 37.5
   if ok&&y<37.5{let cx=4.0f64.clamp(l[0],u[0])-4.;let cz=63.0f64.clamp(l[2],u[2])-63.;if cx.hypot(cz)<39.{ok=false}}
   if ok{if loose{for (cx,cy) in [(-26.0f64,48.0f64),(-2.,48.),(-26.,-48.),(-2.,-48.)]{if cylv(&l,&u,cx,cy,66.,136.)<1.{ok=false}}for cx in [-8.0f64,16.]{let dd=(cx.clamp(l[0],u[0])-cx).hypot(122.0f64.clamp(l[2],u[2])-122.)-10.5;if dd<1.&&y<36.{ok=false}}}else if bd(&l,&u,&([-26.,-33.,108.],[46.,33.,134.],""))<1.{ok=false}}
   if ok&&sh.iter().all(|p|gap(p,&l,&u)>=1.5){best.push((w*d*h-20.*(z-49.)*1.,l,u))}z+=3.}y+=1.}x+=2.}}
  best.sort_by(|a,b|b.0.partial_cmp(&a.0).unwrap());println!("{pn}, {} side: {} fits",if side>0.{"+y"}else{"-y"},best.len());let mut seen=vec![];for b in &best{let key=((b.1[0]/20.).round() as i32,(b.1[2]/20.).round() as i32,(b.2[0]-b.1[0]) as i32);if seen.contains(&key){continue}seen.push(key);println!("   x {:.0}..{:.0}  y {:.0}..{:.0}  z {:.0}..{:.0}",b.1[0],b.2[0],b.1[1],b.2[1],b.1[2],b.2[2]);if seen.len()>=6{break}}}}}
