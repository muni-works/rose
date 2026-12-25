//! Room check: moves all parts around on 76 x 61.5 mm (2026-12-23, module connector lying at the top; the 85 x 56 version is in git at 0e509aec), both sides, with height limits, and reports overlaps and capacitors too far from their chip. No tracks.
//! Run: rustc -O -o /tmp/room tools/room_check.rs; /tmp/room <input> <gap mm> <seed> <million moves> <output> <height under the cards> [start]. The input comes from the exported board and isn't committed.
use std::io::Write;
const W:f64=76.0;const HH:f64=61.5;const G:f64=2.0;const NX:usize=38;const NY:usize=31;
#[derive(Clone)]struct Part{name:String,fixed:bool,h:f64,c:[f64;4],pads:Vec<(f64,f64,usize,f64)>,x:f64,y:f64,r:u8,b:bool,ar:f64}
struct Zone{b:bool,r:[f64;4],h:f64}
fn z(b:bool,x0:f64,y0:f64,x1:f64,y1:f64,h:f64)->Zone{Zone{b,r:[x0,y0,x1,y1],h}}
fn rt(r:u8,x:f64,y:f64)->(f64,f64){match r{0=>(x,y),1=>(y,-x),2=>(-x,-y),_=>(-y,x)}}
fn tr(p:&Part,x:f64,y:f64)->(f64,f64){let y=if p.b{-y}else{y};let(a,b)=rt(p.r,x,y);(p.x+a,p.y+b)}
fn bx(p:&Part,m:f64)->[f64;4]{let a=tr(p,p.c[0],p.c[1]);let b=tr(p,p.c[2],p.c[3]);[a.0.min(b.0)-m,a.1.min(b.1)-m,a.0.max(b.0)+m,a.1.max(b.1)+m]}
fn ov(a:&[f64;4],b:&[f64;4])->f64{let w=a[2].min(b[2])-a[0].max(b[0]);let h=a[3].min(b[3])-a[1].max(b[1]);if w>0.0&&h>0.0{w*h+0.6*w.min(h)}else{0.0}}
struct S{p:Vec<Part>,zones:Vec<Zone>,nets:Vec<Vec<(usize,usize)>>,w:Vec<f64>,pn:Vec<Vec<usize>>,dec:Vec<(usize,usize,usize,f64)>,pd:Vec<Vec<usize>>,grid:Vec<Vec<u16>>,bb:Vec<[f64;4]>,m:f64,q1:usize,q44:usize,xy:Vec<Vec<(f64,f64)>>,nc:Vec<f64>,d15:[usize;4]}
fn cells(b:&[f64;4])->(usize,usize,usize,usize){let f=|v:f64,n:usize|((v/G).max(0.0) as usize).min(n-1);(f(b[0],NX),f(b[1],NY),f(b[2],NX),f(b[3],NY))}
impl S{
 fn put(&mut self,i:usize){let b=bx(&self.p[i],self.m);self.bb[i]=b;{let p=&self.p[i];let v=&mut self.xy[i];for (k,q) in p.pads.iter().enumerate(){v[k]=tr(p,q.0,q.1)}}let c=cells(&b);let s=self.p[i].b as usize*NX*NY;for y in c.1..=c.3{for x in c.0..=c.2{self.grid[s+y*NX+x].push(i as u16)}}}
 fn del(&mut self,i:usize){let b=self.bb[i];let c=cells(&b);let s=self.p[i].b as usize*NX*NY;for y in c.1..=c.3{for x in c.0..=c.2{let g=&mut self.grid[s+y*NX+x];if let Some(k)=g.iter().position(|&v|v==i as u16){g.swap_remove(k);}}}}
 fn over(&self,i:usize)->f64{let b=self.bb[i];let p=&self.p[i];let mut o=0.0;
  let c=cells(&b);let s=p.b as usize*NX*NY;for y in c.1..=c.3{for x in c.0..=c.2{for &j in &self.grid[s+y*NX+x]{let j=j as usize;if j==i{continue}let d=cells(&self.bb[j]);if d.0.max(c.0)==x&&d.1.max(c.1)==y{o+=ov(&b,&self.bb[j])}}}}
  for z in &self.zones{if z.b==p.b&&p.h>z.h-1e-9{o+=1.5*ov(&b,&z.r)}}
  let e=(0.4-b[0]).max(0.0)+(0.4-b[1]).max(0.0)+(b[2]-W+0.4).max(0.0)+(b[3]-HH+0.4).max(0.0);o+e*p.ar.sqrt().max(1.0)*2.0}
 fn net(&self,n:usize)->f64{if self.w[n]==0.0{return 0.0}let(mut a,mut b,mut c,mut d)=(1e9f64,1e9f64,-1e9f64,-1e9f64);for &(i,k) in &self.nets[n]{let(x,y)=self.xy[i][k];a=a.min(x);c=c.max(x);b=b.min(y);d=d.max(y)}(c-a+d-b)*self.w[n]}
 fn ddist(&self,k:usize)->f64{let(c,u,n,_)=self.dec[k];let mut m=1e9f64;for (qi,q) in self.p[c].pads.iter().enumerate(){if q.2!=n{continue}let a=self.xy[c][qi];for (ri,r) in self.p[u].pads.iter().enumerate(){if r.2!=n{continue}let b=self.xy[u][ri];m=m.min((a.0-b.0).powi(2)+(a.1-b.1).powi(2))}}m.sqrt()}
 fn dc(&self,k:usize)->f64{let d=self.ddist(k);let l=self.dec[k].3;0.3*d+if d>l-0.2{3.0*(d-l+0.2)+1.0}else{0.0}}
 fn soft(&self,i:usize)->f64{let mut s:f64=self.pn[i].iter().map(|&n|self.net(n)).sum();s+=self.pd[i].iter().map(|&k|self.dc(k)).sum::<f64>();
  if i==self.q1||i==self.q44{let(a,b)=(&self.p[self.q1],&self.p[self.q44]);let d=(a.x-b.x).hypot(a.y-b.y);if d<20.0{s+=8.0*(20.0-d)}}
  if i==self.q44||self.d15.contains(&i){let e=bx(&self.p[i],0.0)[0];if e<3.0{s+=20.0*(3.0-e)}} s}}
struct R(u64);impl R{fn u(&mut self)->f64{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;(self.0>>11)as f64/(1u64<<53)as f64}fn n(&mut self,n:usize)->usize{(self.u()*n as f64)as usize}}
fn main(){let a:Vec<String>=std::env::args().collect();let t=std::fs::read_to_string(&a[1]).unwrap();let m:f64=a[2].parse().unwrap();let mut r=R(a[3].parse::<u64>().unwrap()*0x9E3779B97F4A7C15|1);let secs:f64=a[4].parse().unwrap();let lowh:f64=a[6].parse().unwrap();
 let mut l=t.lines();let n:usize=l.next().unwrap().parse().unwrap();let mut p=vec![];
 for _ in 0..n{let v:Vec<&str>=l.next().unwrap().split(' ').collect();let f=|i:usize|v[i].parse::<f64>().unwrap();let k=f(10)as usize;let pads=(0..k).map(|j|(f(11+4*j),f(12+4*j),f(13+4*j)as usize,f(14+4*j))).collect();let fixed=v[1]!="*";let c=[f(6),f(7),f(8),f(9)];
  p.push(Part{name:v[0].into(),fixed,h:f(5),c,pads,x:f(2),y:f(3),r:((f(4)/90.0).round()as i32).rem_euclid(4)as u8,b:if fixed{v[1]=="B"}else{r.u()<0.5},ar:(c[2]-c[0])*(c[3]-c[1])})}
 let nn:usize=l.next().unwrap().parse().unwrap();let w:Vec<f64>=l.next().unwrap().split(' ').map(|v|v.parse().unwrap()).collect();let nd:usize=l.next().unwrap().parse().unwrap();
 let dec:Vec<_>=(0..nd).map(|_|{let v:Vec<f64>=l.next().unwrap().split(' ').map(|v|v.parse().unwrap()).collect();(v[0]as usize,v[1]as usize,v[2]as usize,v[3])}).collect();
 let mut nets=vec![vec![];nn];let mut pn=vec![vec![];n];for(i,q)in p.iter().enumerate(){for(k,d)in q.pads.iter().enumerate(){if w[d.2]>0.0{nets[d.2].push((i,k));if !pn[i].contains(&d.2){pn[i].push(d.2)}}}}
 let mut pd=vec![vec![];n];for(k,d)in dec.iter().enumerate(){pd[d.0].push(k);pd[d.1].push(k)}
 let mut zones=vec![z(false,3.0,17.6,73.0,55.6,3.38),z(false,1.4,7.0,74.6,17.6,-1.0),z(false,1.4,17.6,5.0,26.7,-1.0),z(false,70.0,17.6,74.6,26.7,-1.0),
 z(true,1.5,7.0,27.5,22.5,-1.0),z(true,46.7,7.0,72.7,22.5,-1.0),z(true,11.7,43.2,17.3,48.8,-1.0),z(true,56.9,43.2,62.5,48.8,-1.0),z(true,1.5,22.5,27.5,48.8,lowh),z(true,46.7,22.5,72.7,48.8,lowh),z(true,0.0,0.0,W,HH,5.0)];
 for q in &p{if q.fixed&&["U1","J31","J701"].contains(&q.name.as_str()){for d in &q.pads{if d.3>0.0{let c=tr(q,d.0,d.1);let e=d.3/2.0+0.2;zones.push(z(!q.b,c.0-e,c.1-e,c.0+e,c.1+e,-1.0))}}}
  if q.name.starts_with('H'){let e=if ["H5","H6"].contains(&q.name.as_str()){2.6}else if q.name=="H2"{3.45}else{3.45};zones.push(z(true,q.x-e,q.y-e,q.x+e,q.y+e,-1.0))}}
 // the module's and cards' own courtyards are replaced by the zones above
 let skip:Vec<bool>=p.iter().map(|q|["U1","J31","J701"].contains(&q.name.as_str())).collect();
 let fi=|s:&str|p.iter().position(|q|q.name==s).unwrap();let(q1,q44)=(fi("Q1"),fi("Q44"));
 for q in p.iter_mut(){if !q.fixed{q.x=5.0+r.u()*66.0;q.y=5.0+r.u()*51.0;q.r=r.n(4)as u8}}
 let warm=a.len()>7;if warm{for l in std::fs::read_to_string(&a[7]).unwrap().lines(){let v:Vec<&str>=l.split(' ').collect();if let Some(q)=p.iter_mut().find(|q|q.name==v[0]&&!q.fixed){q.b=v[1]=="B";q.x=v[2].parse().unwrap();q.y=v[3].parse().unwrap();q.r=(v[4].parse::<u32>().unwrap()/90) as u8}}}
 let mv:Vec<usize>=(0..n).filter(|&i|!p[i].fixed).collect();
 let gi=|s:&str|p.iter().position(|q|q.name==s).unwrap();let d15=[q44,gi("D27"),gi("D28"),gi("R908")];let xy=p.iter().map(|q|q.pads.iter().map(|d|tr(q,d.0,d.1)).collect()).collect();let mut s=S{xy,nc:vec![],d15,bb:vec![[0.0;4];n],p,zones,nets,w,pn,dec,pd,grid:vec![vec![];2*NX*NY],m,q1,q44};
 for i in 0..n{if !skip[i]{s.put(i)}}
 let t0=std::time::Instant::now();let(mut t,mut lam,mut step,mut it)=(40.0f64,1.0f64,30.0f64,0u64);
 loop{if it&1023==0{let f=it as f64/(secs*1e6);if f>=1.0{break}if warm{t=6.0*(0.02f64/6.0).powf(f);lam=12.0+60.0*f;step=0.15+25.0*(1.0-f).powi(3)}else{t=60.0*(0.02f64/60.0).powf(f);lam=3.0+50.0*f;step=0.15+30.0*(1.0-f).powi(3)}}it+=1;
  let i=mv[r.n(mv.len())];let k=r.u();
  if k<0.12{let j=mv[r.n(mv.len())];if i==j||(s.p[i].ar/s.p[j].ar-1.0).abs()>0.6{continue}
   let e0=lam*(s.over(i)+s.over(j))+s.soft(i)+s.soft(j);#[derive(Clone,Copy)]struct K{x:f64,y:f64,b:bool}let(a,b)=(K{x:s.p[i].x,y:s.p[i].y,b:s.p[i].b},K{x:s.p[j].x,y:s.p[j].y,b:s.p[j].b});let _=(&a,&b);s.del(i);s.del(j);s.p[i].x=b.x;s.p[i].y=b.y;s.p[i].b=b.b;s.p[j].x=a.x;s.p[j].y=a.y;s.p[j].b=a.b;s.put(i);s.put(j);
   let e1=lam*(s.over(i)+s.over(j))+s.soft(i)+s.soft(j);if e1>e0&&r.u()>((e0-e1)/t).exp(){s.del(i);s.del(j);s.p[i].x=a.x;s.p[i].y=a.y;s.p[i].b=a.b;s.p[j].x=b.x;s.p[j].y=b.y;s.p[j].b=b.b;s.put(i);s.put(j)}continue}
  let old=(s.p[i].x,s.p[i].y,s.p[i].r,s.p[i].b);let e0=lam*s.over(i)+s.soft(i);s.del(i);
  {let tgt=if k<0.2&&!s.pd[i].is_empty(){let d=s.dec[s.pd[i][r.n(s.pd[i].len())]];let o=if d.0==i{d.1}else{d.0};Some((s.p[o].x,s.p[o].y,s.p[o].b))}else{None};
   let q=&mut s.p[i];match tgt{Some((x,y,b))=>{q.x=x+(r.u()-0.5)*9.0;q.y=y+(r.u()-0.5)*9.0;if r.u()<0.8{q.b=b}else{q.b=!b}}None=>{if k<0.30{q.b=!q.b}else if k<0.42{q.r=r.n(4)as u8}if k>0.38||k<0.25{q.x+=(r.u()-0.5)*2.0*step;q.y+=(r.u()-0.5)*2.0*step}}}
   q.x=q.x.clamp(0.5,W-0.5);q.y=q.y.clamp(0.5,HH-0.5)}
  s.put(i);let e1=lam*s.over(i)+s.soft(i);if e1>e0&&r.u()>((e0-e1)/t).exp(){s.del(i);s.p[i].x=old.0;s.p[i].y=old.1;s.p[i].r=old.2;s.p[i].b=old.3;s.put(i)}}
 let mut o=std::fs::File::create(&a[5]).unwrap();for q in &s.p{let b=bx(q,0.0);writeln!(o,"{} {} {:.3} {:.3} {} {:.2} {:.2} {:.2} {:.2} {} {}",q.name,if q.b{"B"}else{"F"},q.x,q.y,q.r as u32*90,b[0],b[1],b[2],b[3],q.h,q.fixed as u8).unwrap()}
 println!("{:.0} s",t0.elapsed().as_secs_f64());s.m=0.0;for i in 0..n{s.bb[i]=bx(&s.p[i],0.0)}let mut bad=vec![];for i in 0..n{if skip[i]||s.p[i].fixed{continue}let v=s.over(i);if v>0.02{bad.push((v,s.p[i].name.clone(),s.p[i].ar))}}bad.sort_by(|a,b|b.0.total_cmp(&a.0));
 let mut dd:Vec<(f64,String)>=(0..s.dec.len()).filter(|&k|s.ddist(k)>s.dec[k].3).map(|k|(s.ddist(k),format!("{}-{} {:.1}",s.p[s.dec[k].0].name,s.p[s.dec[k].1].name,s.ddist(k)))).collect();dd.sort_by(|a,b|b.0.total_cmp(&a.0));
 let hp:f64=(0..s.nets.len()).map(|n|s.net(n)).sum();
 println!("margin {} seed {} lowh {} moves {}M: parts overlapping {} ({}), caps over limit {}/{}: {}; wire {:.0}; Q1-Q44 {:.1}",m,a[3],lowh,it/1_000_000,bad.len(),bad.iter().take(12).map(|b|format!("{} {:.1}",b.1,b.0)).collect::<Vec<_>>().join(" "),dd.len(),s.dec.len(),dd.iter().take(10).map(|d|d.1.clone()).collect::<Vec<_>>().join(", "),hp,(s.p[q1].x-s.p[q44].x).hypot(s.p[q1].y-s.p[q44].y));}
