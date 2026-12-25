// exported shell against the agreed shape: closed edges, volume, and points inside/outside on a 0.7 grid of rays along x
fn want(p:P)->f64{let s=sk(p);if s>4.{return s}let mut d=s.max(-(s+2.5));
 if p[0]>38.{d=d.max(-(grille(0,p[1]/0.85,(p[2]-63.)/0.85)*0.85))}
 if p[1].abs()>36.{d=d.max(-(ear(p[0]+14.,p[2]-100.)))}
 if p[0]>32.{let er=(p[1].abs()-25.).hypot(p[2]-107.);let u=p[0]-46.52;d=d.max(-((er-7.5-0.75*u.max(0.))/if u>0.{1.25}else{1.}))}
 d=d.max(-((p[0]-17.).abs()-0.5).max(-s-0.9));
 let(r,y)=((p[0]+5.).hypot(p[2]-50.),p[1].abs());let k=((r/43.).powf(2.5)+(y/33.).powf(2.5)).powf(0.4);d=d.max(-(k-1.)*r.hypot(y)/k.max(0.3));
 let b:f64=(-30.-p[0]).max(p[0]-17.).max(y-32.).max(p[2]-44.);d.max(-b)}
fn main(){setup();EAR.store(2,std::sync::atomic::Ordering::Relaxed);let a:Vec<String>=std::env::args().collect();let b=std::fs::read(&a[1]).unwrap();let n=(b.len()-84)/50;let mut e=std::collections::HashMap::new();let mut vol=0.;let st=0.7;let(oy,oz)=(-62.013,30.017);let(ny,nz)=(178usize,180usize);let mut hit:Vec<Vec<f64>>=vec![vec![];ny*nz];
 for t in 0..n{let p:Vec<P>=(0..3).map(|q|std::array::from_fn(|k|{let o=84+50*t+12+12*q+4*k;f32::from_le_bytes(b[o..o+4].try_into().unwrap()) as f64})).collect();
  vol+=(p[0][0]*(p[1][1]*p[2][2]-p[1][2]*p[2][1])-p[0][1]*(p[1][0]*p[2][2]-p[1][2]*p[2][0])+p[0][2]*(p[1][0]*p[2][1]-p[1][1]*p[2][0]))/6.;
  for i in 0..3{let k=|q:P|[(q[0]*1e3).round() as i64,(q[1]*1e3).round() as i64,(q[2]*1e3).round() as i64];*e.entry((k(p[i]),k(p[(i+1)%3]))).or_insert(0i32)+=1;*e.entry((k(p[(i+1)%3]),k(p[i]))).or_insert(0)-=1;}
  let mm=|k:usize|(p.iter().map(|v|v[k]).fold(9e9,f64::min),p.iter().map(|v|v[k]).fold(-9e9,f64::max));let(y0,y1)=mm(1);let(z0,z1)=mm(2);
  let ar=(p[1][1]-p[0][1])*(p[2][2]-p[0][2])-(p[1][2]-p[0][2])*(p[2][1]-p[0][1]);if ar.abs()<1e-12{continue}
  for i in ((y0-oy)/st).ceil().max(0.) as usize..=((y1-oy)/st).floor().max(-1.).min(ny as f64-1.) as i64 as usize{if i>=ny{break}for j in ((z0-oz)/st).ceil().max(0.) as usize..=((z1-oz)/st).floor().max(0.) as usize{if j>=nz{break}let(y,z)=(oy+i as f64*st,oz+j as f64*st);if y>y1||z>z1{continue}
   let w1=((y-p[0][1])*(p[2][2]-p[0][2])-(z-p[0][2])*(p[2][1]-p[0][1]))/ar;let w2=((p[1][1]-p[0][1])*(z-p[0][2])-(p[1][2]-p[0][2])*(y-p[0][1]))/ar;if w1>=0.&&w2>=0.&&w1+w2<=1.{hit[i*nz+j].push(p[0][0]+w1*(p[1][0]-p[0][0])+w2*(p[2][0]-p[0][0]))}}}}
 let(mut odd,mut tot,mut miss,mut extra)=(0,0usize,vec![],vec![]);for i in 0..ny{for j in 0..nz{let h=&mut hit[i*nz+j];h.sort_by(|a,b|a.partial_cmp(b).unwrap());h.dedup_by(|a,b|(*a-*b).abs()<1e-6);if h.len()%2==1{odd+=1;continue}for k in 0..200{let p=[-80.+k as f64*st,oy+i as f64*st,oz+j as f64*st];let ins=h.iter().filter(|x|**x<p[0]).count()%2==1;let d=want(p);tot+=1;if ins&&d>0.{extra.push((d,p))}else if !ins&&d<0.{miss.push((-d,p))}}}}
 for(nm,v)in[("missing",&mut miss),("too much",&mut extra)]{v.sort_by(|a,b|b.0.partial_cmp(&a.0).unwrap());println!("{nm}: deeper than 0.15: {}, 0.3: {}; worst {:.2?}",v.iter().filter(|q|q.0>0.15).count(),v.iter().filter(|q|q.0>0.3).count(),v.iter().take(5).map(|q|(q.0,q.1.map(|x|x.round()))).collect::<Vec<_>>())}
 println!("{n} triangles, open edges {}, volume {:.2} cm3, {tot} points, rays with odd count {odd}",e.values().filter(|x|**x!=0).count(),vol/1000.)}
