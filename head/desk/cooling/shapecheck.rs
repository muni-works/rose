fn inside(x:f64,y:f64,z:f64,g:&dyn Fn(&str,f64)->f64)->bool{let bx=|v:f64,a:f64,b:f64|v>a&&v<b;let r=(x-4.).hypot(y);let turn=|a:f64|{let q=a.to_radians();((x-4.)*q.cos()+y*q.sin(),-(x-4.)*q.sin()+y*q.cos())};let s=y.signum();let ay=y.abs();
 for(px,py)in[(-22.,14.),(4.,21.)]{if (x-px).hypot(ay-py)<4.5&&bx(z,86.3,92.5){return true}}
 if r<24.0&&bx(z,37.,81.)||r<23.2&&bx(z,80.,85.4){return false}
 if [(19.5,31.0),(-42.4,31.)].iter().any(|h:&(f64,f64)|(x-h.0).hypot(ay-h.1)<1.7&&bx(z,39.,45.)){return false}
 let w=g("wall",25.4);let(u,v)=turn(s*63.43);let at=g("arm",44.);let aw=g("armw",4.);
 let mut c=r<w&&bx(z,41.,88.4)||r<26.9&&bx(z,38.7,42.4)||bx(u,24.6,34.6)&&v.abs()<aw&&bx(z,40.,at)||(x-19.5).hypot(ay-31.)<4.2&&bx(z,40.,44.)||bx(u,24.6,29.6)&&v.abs()<5.&&bx(z,43.,58.);
 if c{let h=g("dia",5.8)/2f64.sqrt();let n=g("cols",14.);let pz=g("rowh",5.5);for j in 0..g("rows",7.) as i32{for i in 0..n as i32{let(u,v)=turn(g("off0",67.5)+360./n*(i as f64+0.5*j as f64));if u>0.&&v.abs()+(z-g("row0",48.3)-pz*j as f64).abs()<h&&bx(u,0.,31.){c=false}}}
  let(u,v)=turn(67.5);if bx(u,21.,29.)&&v.abs()<6.&&bx(z,72.,81.){c=false}if r<12.&&bx(z,84.,90.){c=false}
  if [30.5,120.5,210.5,300.5].iter().any(|&q|{let(u,v)=turn(q);(u-19.25).hypot(v)<1.7})&&bx(z,84.,90.){c=false}}
 if c{return true}if r<24.7{return false}
 if (x+42.4).hypot(ay-31.)<4.2&&bx(z,40.,44.){return true}
 if bx(x,-26.8,-14.)&&bx(ay,9.0,18.9)&&bx(z,83.7,88.27){return true}
 if (x+19.9).hypot(ay-33.1)<12.63||(x+42.4).hypot(ay-31.)<5.3&&z>43.9&&z<46.{return false}
 let f=g("fin",0.);if f>0.&&!(r<g("off",0.)&&bx(z,48.,79.6))&&bx(x,g("finx",-30.),-14.)&&bx(ay,g("finy",17.),g("finy",17.)+g("finw",3.))&&z>42.7&&z<f{return true}
 bx(x,-41.5,-29.3)&&bx(ay,12.,25.2)&&bx(z,40.8,44.9)||bx(x,-42.3,-30.)&&bx(ay,24.9,31.2)&&bx(z,40.77,44.85)||bx(x,-34.,-12.)&&bx(ay,8.4,20.6)&&bx(z,42.63,45.)}
// Lower half of the mini's inner frame: is the exported STL the shape that was drawn? The shape is written here a second time as plain formulas and compared column by column with the file.
// usage: shapecheck frame.stl and the same settings as framestress. Prints both volumes, where they disagree, and section areas
fn main(){let a:Vec<String>=std::env::args().collect();let ar=a[2..].to_vec();let g=move |k:&str,d:f64|ar.iter().find_map(|s|s.strip_prefix(k).and_then(|q|q.strip_prefix("="))).map_or(d,|v|v.parse().unwrap());let inside=|x:f64,y:f64,z:f64|inside(x,y,z,&g);let b=std::fs::read(&a[1]).unwrap();let f=|o:usize|f32::from_le_bytes([b[o],b[o+1],b[o+2],b[o+3]]) as f64;
 let t:Vec<[[f64;3];3]>=(0..(b.len()-84)/50).map(|i|std::array::from_fn(|v|std::array::from_fn(|k|f(84+i*50+12+v*12+k*4)))).collect();
 let vol:f64=t.iter().map(|t|(t[0][0]*(t[1][1]*t[2][2]-t[1][2]*t[2][1])-t[0][1]*(t[1][0]*t[2][2]-t[1][2]*t[2][0])+t[0][2]*(t[1][0]*t[2][1]-t[1][1]*t[2][0]))/6.).sum();
 let h=0.2;let(n,m)=(400usize,380usize);let(x0,y0)=(-48.013,-37.007);let dz=0.1;let nz=550;let z0=38.4;let mut col=vec![vec![];n*m];
 for t in &t{let mn=|k:usize|t.iter().map(|p|p[k]).fold(9e9,f64::min);let mx=|k:usize|t.iter().map(|p|p[k]).fold(-9e9,f64::max);let d=(t[1][0]-t[0][0])*(t[2][1]-t[0][1])-(t[2][0]-t[0][0])*(t[1][1]-t[0][1]);if d.abs()<1e-12{continue}
  for i in (((mn(0)-x0)/h).floor().max(0.) as usize)..=(((mx(0)-x0)/h).ceil() as usize).min(n-1){for j in (((mn(1)-y0)/h).floor().max(0.) as usize)..=(((mx(1)-y0)/h).ceil() as usize).min(m-1){let(x,y)=(x0+i as f64*h,y0+j as f64*h);let u=((x-t[0][0])*(t[2][1]-t[0][1])-(t[2][0]-t[0][0])*(y-t[0][1]))/d;let v=((t[1][0]-t[0][0])*(y-t[0][1])-(x-t[0][0])*(t[1][1]-t[0][1]))/d;if u>=0.&&v>=0.&&u+v<=1.{col[i*m+j].push(t[0][2]+u*(t[1][2]-t[0][2])+v*(t[2][2]-t[0][2]))}}}}
 let secs=[41.5,43.5,44.6,50.4,65.4,76.3,87.,90.];let mut sa=vec![[0.0f64;2];secs.len()];let mut bad=vec![false;n*m*nz];let(mut vs,mut vf,mut bd)=(0u64,0u64,0u64);
 for i in 0..n{for j in 0..m{let c=&mut col[i*m+j];c.sort_by(|a,b|a.partial_cmp(b).unwrap());let(x,y)=(x0+i as f64*h,y0+j as f64*h);
  for k in 0..nz{let z=z0+(k as f64+0.5)*dz;let p=c.iter().filter(|&&q|q<z).count()%2==1;let q=inside(x,y,z);vs+=p as u64;vf+=q as u64;if p!=q{bd+=1;bad[(i*m+j)*nz+k]=true}}
  for(s,&z)in secs.iter().enumerate(){if c.iter().filter(|&&q|q<z).count()%2==1{sa[s][0]+=h*h}if inside(x,y,z){sa[s][1]+=h*h}}}}
 let c=h*h*dz/1000.;println!("file {:.3} cm3 (triangles), {:.3} (columns); drawn {:.3}; they disagree in {:.4} cm3",vol/1000.,vs as f64*c,vf as f64*c,bd as f64*c);
 let mut thick=0;for i in 1..n-1{for j in 1..m-1{for k in 3..nz-3{if (0..3).all(|a|(0..3).all(|b|(0..3).all(|d|bad[((i+a-1)*m+j+b-1)*nz+k+d-1]))){thick+=1;if thick<4{println!("  a block of 0.5 mm disagrees at {:.1} {:.1} {:.1}",x0+i as f64*h,y0+j as f64*h,z0+k as f64*dz)}}}}}
 println!("places thicker than 0.5 mm in every direction: {thick}");for(s,z)in secs.iter().enumerate(){println!("section z {z}: file {:.1} mm2, drawn {:.1}",sa[s][0],sa[s][1])}}

