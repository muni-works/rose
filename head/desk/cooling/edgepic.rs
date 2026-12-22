use std::fs;type P=[f64;3];
fn load(p:&str)->Vec<[P;3]>{let b=fs::read(p).unwrap();let n=(b.len()-84)/50;(0..n).map(|i|{let o=84+i*50+12;let f=|k:usize|f32::from_le_bytes(b[o+k*4..o+k*4+4].try_into().unwrap()) as f64;[[f(0),f(1),f(2)],[f(3),f(4),f(5)],[f(6),f(7),f(8)]]}).collect()}
const D:[f64;34]=[-59.9,-24.1,-24.7,-44.7,-19.5,-46.1,-14.5,-46.1,-11.,-45.5,16.1,-36.6,30.2,-17.5,34.1,-9.1,35.5,0.,34.1,9.1,30.2,17.5,16.1,36.6,-11.,45.5,-14.5,46.1,-19.5,46.1,-24.7,44.7,-59.9,24.1];
fn cast(ox:f64,a:f64,p:&[f64])->f64{let(s,c)=a.sin_cos();let n=p.len()/2;let mut b=1e9;for i in 0..n{let j=(i+1)%n;let(px,py)=(p[2*i]-ox,p[2*i+1]);let(ex,ey)=(p[2*j]-ox-px,p[2*j+1]-py);let d=c*ey-s*ex;if d.abs()<1e-12{continue}let t=(px*ey-py*ex)/d;let u=(px*s-py*c)/d;if t>0.&&u>= -1e-9&&u<=1.&&t<b{b=t}}b}
fn main(){let(w,h)=(620usize,470usize);let mut img=vec![250u8;w*2*h*2*3];
 for (row,(stl,rings,sc,zb,ox,ppm)) in [("mini-shell.stl","skul-mini-rings.loon",1.0,33.0,-10.0,3.55),("pro-shell.stl","skul-pro-rings.loon",1.45,45.0,-14.0,2.4)].iter().enumerate(){
  let t=load(&format!("/tmp/skul-loon/r/{stl}"));let src=fs::read_to_string(format!("/tmp/skul-noprint/head/desk/loon/{rings}")).unwrap();
  let r:Vec<(f64,Vec<f64>)>=src.split("\n  #[").skip(1).map(|s|(s.split_whitespace().next().unwrap().parse().unwrap(),s.split("#[").nth(1).unwrap().split(']').next().unwrap().split_whitespace().map(|v|v.parse().unwrap()).collect())).collect();
  let o:Vec<f64>=(0..17).flat_map(|i|[4.+(D[2*i]-4.)*sc,D[2*i+1]*sc]).collect();
  let z8:Vec<f64>=(0..720).map(|i|{let a=(i as f64)*0.5f64.to_radians();let e=cast(*ox,a,&o);let mut z=zb+0.01;while z<zb+45.{let k=(0..r.len()-1).find(|&k|r[k].0<=z&&r[k+1].0>z).unwrap();let f=(z-r[k].0)/(r[k+1].0-r[k].0);let m:Vec<f64>=(0..192).map(|q|r[k].1[q]*(1.-f)+r[k+1].1[q]*f).collect();if cast(*ox,a,&m)-e>=0.8{break}z+=0.2}if z<zb+0.1{0.}else{z}}).collect();
  for (cn,(az,el)) in [(150f64,-18f64),(95.,-6.)].iter().enumerate(){let(sa,ca)=az.to_radians().sin_cos();let(se,ce)=el.to_radians().sin_cos();
   let view=[ca*ce,sa*ce,se];let right=[-sa,ca,0.];let up=[-ca*se,-sa*se,ce];let dt=|a:P,b:P|a[0]*b[0]+a[1]*b[1]+a[2]*b[2];let mid=[if row==0{-10.}else{-20.},0.,if row==0{95.}else{136.}];
   let mut zz=vec![-1e9f64;w*h];for q in &t{let p:Vec<P>=q.iter().map(|v|{let d=[v[0]-mid[0],v[1]-mid[1],v[2]-mid[2]];[w as f64/2.+dt(d,right)*ppm,h as f64/2.-dt(d,up)*ppm,dt(d,view)]}).collect();
    let(u,v)=([q[1][0]-q[0][0],q[1][1]-q[0][1],q[1][2]-q[0][2]],[q[2][0]-q[0][0],q[2][1]-q[0][1],q[2][2]-q[0][2]]);let n=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];let l=dt(n,n).sqrt();if l<1e-12{continue}let nn=[n[0]/l,n[1]/l,n[2]/l];let fr=dt(nn,view);
    let den=(p[1][0]-p[0][0])*(p[2][1]-p[0][1])-(p[2][0]-p[0][0])*(p[1][1]-p[0][1]);if den.abs()<1e-12{continue}
    let b=|k:usize,g:fn(f64,f64)->f64|g(g(p[0][k],p[1][k]),p[2][k]);for y in (b(1,f64::min).floor().max(0.) as usize)..=(b(1,f64::max).ceil().min(h as f64-1.).max(0.) as usize){for x in (b(0,f64::min).floor().max(0.) as usize)..=(b(0,f64::max).ceil().min(w as f64-1.).max(0.) as usize){
     let(fx,fy)=(x as f64+0.5,y as f64+0.5);let s=((fx-p[0][0])*(p[2][1]-p[0][1])-(p[2][0]-p[0][0])*(fy-p[0][1]))/den;let k=((p[1][0]-p[0][0])*(fy-p[0][1])-(fx-p[0][0])*(p[1][1]-p[0][1]))/den;if s< -1e-6||k< -1e-6||s+k>1.+1e-6{continue}
     let d=p[0][2]+s*(p[1][2]-p[0][2])+k*(p[2][2]-p[0][2]);if d<=zz[y*w+x]{continue}zz[y*w+x]=d;let wp:P=std::array::from_fn(|c|q[0][c]+s*u[c]+k*v[c]);
     let a=(wp[1].atan2(wp[0]-ox).to_degrees()+360.)%360.;let cut=wp[2]<z8[((a*2.) as usize).min(719)]&&fr>0.&&(wp[0]-ox).hypot(wp[1])>=cast(*ox,a.to_radians(),&o)-0.05;let sh=0.35+0.6*(fr.max(0.)*0.6+0.4*(nn[2]*0.5+0.5));let c=if cut{[240.,95.,20.]}else if fr<=0.{[120.,120.,125.]}else{[225.,225.,220.]};
     let at=((row*h+y)*w*2+cn*w+x)*3;for m in 0..3{img[at+m]=(c[m]*if cut{0.9}else{sh.min(1.)}) as u8}}}}}}
 let mut out=format!("P6\n{} {}\n255\n",w*2,h*2).into_bytes();out.extend(img);fs::write("/tmp/skul-loon/edge.ppm",out).unwrap();}
