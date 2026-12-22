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
// is every point of the exported surface within TOL of the drawn shape's surface, and the other way round? usage: shapefine frame.stl TOL settings...
fn main(){let a:Vec<String>=std::env::args().collect();let tol:f64=a[2].parse().unwrap();let ar=a[3..].to_vec();let g=move |k:&str,d:f64|ar.iter().find_map(|s|s.strip_prefix(k).and_then(|q|q.strip_prefix("="))).map_or(d,|v|v.parse().unwrap());let ins=|p:[f64;3]|inside(p[0],p[1],p[2],&g);
 let b=std::fs::read(&a[1]).unwrap();let f=|o:usize|f32::from_le_bytes([b[o],b[o+1],b[o+2],b[o+3]]) as f64;let t:Vec<[[f64;3];3]>=(0..(b.len()-84)/50).map(|i|std::array::from_fn(|v|std::array::from_fn(|k|f(84+i*50+12+v*12+k*4)))).collect();
 // a point is near the drawn surface when a small ball round it holds both inside and outside
 let dirs:Vec<[f64;3]>=(0..60).map(|i|{let z=1.-2.*(i as f64+0.5)/60.;let r=(1.-z*z).sqrt();let q=i as f64*2.399963;[r*q.cos(),r*q.sin(),z]}).collect();
 let near=|p:[f64;3]|{let c=ins(p);[1.0,0.5].iter().any(|s|dirs.iter().any(|d|ins([p[0]+d[0]*tol*s,p[1]+d[1]*tol*s,p[2]+d[2]*tol*s])!=c))};
 let(mut n,mut bad)=(0u64,vec![]);for t in &t{let l=(0..3).map(|e|(0..3).map(|k|(t[e][k]-t[(e+1)%3][k]).powi(2)).sum::<f64>().sqrt()).fold(0.,f64::max);let m=((l/0.4).ceil() as usize).clamp(1,120);for u in 0..=m{for v in 0..=m-u{if m>1&&(u+v)%2==1{continue}let(p,q)=(u as f64/m as f64,v as f64/m as f64);let x:[f64;3]=std::array::from_fn(|k|t[0][k]+(t[1][k]-t[0][k])*p+(t[2][k]-t[0][k])*q);n+=1;if !near(x){bad.push(x)}}}}
 println!("exported surface: {n} points, {} further than {tol} mm from the drawn one",bad.len());for p in bad.iter().step_by((bad.len()/8).max(1)){println!("   {p:.2?}")}}
