use std::{fs,thread};
type V=[f32;3];
fn load(p:&str)->Vec<[V;3]>{let b=fs::read(p).unwrap();let n=if b.len()>84{u32::from_le_bytes(b[80..84].try_into().unwrap()) as usize}else{0};
 if b.len()==84+50*n{(0..n).map(|i|{let o=84+50*i+12;let f=|k:usize|f32::from_le_bytes(b[o+4*k..o+4*k+4].try_into().unwrap());[[f(0),f(1),f(2)],[f(3),f(4),f(5)],[f(6),f(7),f(8)]]}).collect()}
 else{let s=String::from_utf8_lossy(&b);let v:Vec<V>=s.lines().filter_map(|l|l.trim().strip_prefix("vertex").map(|r|{let a:Vec<f32>=r.split_whitespace().map(|x|x.parse().unwrap()).collect();[a[0],a[1],a[2]]})).collect();v.chunks(3).map(|c|[c[0],c[1],c[2]]).collect()}}
fn s(a:V,b:V)->V{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]} fn d(a:V,b:V)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn at(a:V,u:V,t:f32)->V{[a[0]+u[0]*t,a[1]+u[1]*t,a[2]+u[2]*t]}
fn pt(p:V,t:&[V;3])->f32{let(a,b,c)=(t[0],t[1],t[2]);let(ab,ac)=(s(b,a),s(c,a));let n=[ab[1]*ac[2]-ab[2]*ac[1],ab[2]*ac[0]-ab[0]*ac[2],ab[0]*ac[1]-ab[1]*ac[0]];let nn=d(n,n);
 let seg=|a:V,b:V|{let u=s(b,a);let k=(d(s(p,a),u)/d(u,u).max(1e-12)).clamp(0.,1.);let q=s(p,at(a,u,k));d(q,q)};
 let mut m=seg(a,b).min(seg(b,c)).min(seg(c,a));
 if nn>1e-10{let ap=s(p,a);let cr=|u:V,v:V|[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];let v=d(cr(ap,ac),n)/nn;let w=d(cr(ab,ap),n)/nn;if v>=0.&&w>=0.&&v+w<=1.{let h=d(ap,n);m=m.min(h*h/nn)}}m.sqrt()}
fn bb(t:&[[V;3]])->(V,V){let mut l=[9e9;3];let mut h=[-9e9f32;3];for a in t{for v in a{for k in 0..3{l[k]=v[k].min(l[k]);h[k]=v[k].max(h[k])}}}(l,h)}
struct F{h:f32,o:V,n:[usize;3],g:Vec<f32>}
impl F{fn new(H:f32,t:&Vec<[V;3]>,o:V,hi:V)->F{let n=[0,1,2].map(|k|((hi[k]-o[k])/H) as usize+2);let nt=16;
  let g=thread::scope(|sc|{let hs:Vec<_>=(0..nt).map(|w|sc.spawn(move||{let mut r=vec![];for i in (n[0]*w/nt)..(n[0]*(w+1)/nt){for j in 0..n[1]{for k in 0..n[2]{let p=[o[0]+H*i as f32,o[1]+H*j as f32,o[2]+H*k as f32];r.push(t.iter().map(|a|pt(p,a)).fold(9e9,f32::min))}}}r})).collect();hs.into_iter().flat_map(|h|h.join().unwrap()).collect()});F{h:H,o,n,g}}
 fn q(&self,p:V)->f32{let H=self.h;let mut i=[0usize;3];let mut f=[0f32;3];for k in 0..3{let u=(p[k]-self.o[k])/H;if u<0.||u>=(self.n[k]-1) as f32{return 999.}i[k]=u as usize;f[k]=u-i[k] as f32}
  let mut r=0.;for c in 0..8usize{let mut w=1.;let mut j=[0;3];for k in 0..3{let b=c>>k&1;j[k]=i[k]+b;w*=if b==1{f[k]}else{1.-f[k]}}r+=w*self.g[(j[0]*self.n[1]+j[1])*self.n[2]+j[2]]}r}}
fn main(){let head=load("/tmp/shell/so.stl");let m="/tmp/rose-hull.8p74/bow2/m/measured/";let lug=load(&format!("{m}cnc-support-lug.stl"));let bow=load(&format!("{m}cnc-support-bow.stl"));
 for(n,t)in[("head",&head),("lug",&lug),("bow",&bow)]{println!("{n} {} {:?}",t.len(),bb(t))}
 // surface points, about one per 2 mm
 let mut seen=std::collections::HashSet::new();let mut ps:Vec<V>=vec![];
 for t in &head{let l=(0..3).map(|k|{let u=s(t[k],t[(k+1)%3]);d(u,u).sqrt()}).fold(0.,f32::max);let n=(l/1.5).ceil() as i32;for i in 0..=n{for j in 0..=n-i{let(a,b)=(i as f32/n as f32,j as f32/n as f32);let p=at(at(t[0],s(t[1],t[0]),a),s(t[2],t[0]),b);if seen.insert([0,1,2].map(|k|(p[k]/2.).floor() as i32)){ps.push([p[0]+5.,p[1],p[2]-50.])}}}}
 println!("points {}",ps.len());
 let fl=F::new(2.,&lug,[-120.,-110.,320.],[120.,130.,470.]);let fb=F::new(6.,&bow,[-125.,-200.,300.],[125.,200.,690.]);println!("fields");
 let(ps,fl,fb)=(&ps,&fl,&fb);
 for ax in [74.0f32,78.,82.,86.,89.5]{ 
  let r:Vec<_>=thread::scope(|sc|{let hs:Vec<_>=(-19i32..=20).map(|nod|sc.spawn(move||{let(sn,cn)=(nod as f32).to_radians().sin_cos();let mut o=[(999f32,0,0,0,[0f32;3]);3];
   for ti in -38i32..=38{let tu=ti as f32*2.5;let(st,ct)=tu.to_radians().sin_cos();
    for p in ps{let(x,z)=(p[0]*cn+p[2]*sn,-p[0]*sn+p[2]*cn);let q=[x*ct-p[1]*st,x*st+p[1]*ct,z+330.5+ax];
     let a=fl.q(q).min(fl.q([-q[0],-q[1],q[2]]));if a<o[0].0{o[0]=(a,nod,(tu) as i32,0,q)}
     for sw in -7i32..=7{let(ss,cs)=(sw as f32*10.).to_radians().sin_cos();let zz=q[2]-356.;let b=fb.q([q[0]*cs-zz*ss,q[1],q[0]*ss+zz*cs+356.]);let k=if sw==0{1}else{2};if b<o[k].0{o[k]=(b,nod,tu as i32,sw*10,q)}}}}o})).collect();hs.into_iter().map(|h|h.join().unwrap()).collect()});
  for(k,n)in["lug","bow upright","bow swung"].iter().enumerate(){let b=r.iter().map(|o|o[k]).min_by(|a,b|a.0.total_cmp(&b.0)).unwrap();let lv=r[19][k];println!("axis {ax} {n}: {:.1} at nod {} turn {} swing {} point {:.0?} | level {:.1}",b.0,b.1,b.2,b.3,b.4,lv.0)}
  // lowest head point
 }
 // neck: shoulder and stem and lower half round r31, h 0..15.5 ; foot
 for ax in [74.0f32,89.5]{let mut m=(999f32,[0f32;3]);for i in 0..360{let(sa,ca)=(i as f32).to_radians().sin_cos();
   for h in 0..=90{let h=h as f32;if h>ax{continue}let mut rr:f32=if h<=ax-58.{31.5}else{26.5};let dz=ax-h;if dz<41.{let mut r=0f32;while((r*ca).hypot(dz)/41.).powf(2.5)+((r*sa).abs()/31.).powf(2.5)<1.{r+=0.1}rr=rr.max(r)}let q=[rr*ca,rr*sa,330.5+h];let a=fl.q(q).min(fl.q([-q[0],-q[1],q[2]]));if a<m.0{m=(a,q)}}}println!("neck axis {ax}: lug {:.1} at {:.0?}",m.0,m.1)}
}
