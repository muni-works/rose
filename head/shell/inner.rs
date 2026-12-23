// rings of the shell's inside: 2.5 wall, 1.85 at three spots, thicker edge along the seam's upper left and at two lower spots where board and frame leave 1.4 while the halves slide on
// args: board.txt left.stl right.stl n step out.loon NAME
const CX:f64=-13.;const C0:P=[-13.,0.,92.];const NT:usize=240;const NF:usize=120;
const G:f64=0.5;const O:P=[-84.,-60.,28.];const N:[usize;3]=[284,240,256];
fn dir(t:f64,f:f64)->P{[f.sin()*t.cos(),f.sin()*t.sin(),f.cos()]}
fn look(tb:&[f64],p:P)->f64{let q=add(p,C0,-1.);let f=(q[2]/len(q).max(1e-9)).clamp(-1.,1.).acos()/std::f64::consts::PI*(NF as f64-1.);let t=q[1].atan2(q[0]).rem_euclid(std::f64::consts::TAU)/std::f64::consts::TAU*NT as f64;let(i,j)=((f as usize).min(NF-2),t as usize%NT);let(u,v)=(f-i as f64,t-t.floor());let g=|a:usize,b:usize|tb[a*NT+b%NT];(g(i,j)*(1.-v)+g(i,j+1)*v)*(1.-u)+(g(i+1,j)*(1.-v)+g(i+1,j+1)*v)*u}
fn main(){setup();let a:Vec<String>=std::env::args().collect();let n:usize=a[4].parse().unwrap();let st:f64=a[5].parse().unwrap();
 let mut pts:Vec<P>=std::fs::read_to_string(&a[1]).unwrap().lines().map(|l|{let v:Vec<f64>=l.split(' ').map(|x|x.parse().unwrap()).collect();[v[0],v[1],v[2]]}).collect();
 for file in &a[2..4]{let b=std::fs::read(file).unwrap();for t in 0..(b.len()-84)/50{let v:Vec<P>=(0..3).map(|q|std::array::from_fn(|k|{let o=84+50*t+12+12*q+4*k;f32::from_le_bytes(b[o..o+4].try_into().unwrap()) as f64})).collect();let l=(0..3).map(|q|len(add(v[q],v[(q+1)%3],-1.))).fold(0.,f64::max);let m=(l/0.7).ceil().max(1.) as usize;for x in 0..=m{for y in 0..=m-x{pts.push(std::array::from_fn(|k|v[0][k]+(v[1][k]-v[0][k])*x as f64/m as f64+(v[2][k]-v[0][k])*y as f64/m as f64))}}}}
 let id=|c:[usize;3]|(c[0]*N[1]+c[1])*N[2]+c[2];let mut oc=vec![false;N[0]*N[1]*N[2]];let gap=1.6;
 for p in &pts{let c:[i64;3]=std::array::from_fn(|m|((p[m]-O[m])/G).floor() as i64);for x in -4i64..=4{for y in -4i64..=4{for z in -4i64..=4{let q=[c[0]+x,c[1]+y,c[2]+z];if (0..3).any(|m|q[m]<0||q[m]>=N[m] as i64){continue}if (0..3).map(|m|(O[m]+(q[m] as f64+0.5)*G-p[m]).powi(2)).sum::<f64>()<gap*gap{oc[id([q[0] as usize,q[1] as usize,q[2] as usize])]=true}}}}}
 let is=((17.-O[0])/G) as usize;for j in 0..N[1]{for k in 0..N[2]{for i in 1..is{if oc[id([i-1,j,k])]{oc[id([i,j,k])]=true}}for i in (is..N[0]-1).rev(){if oc[id([i+1,j,k])]{oc[id([i,j,k])]=true}}}}
 let hit=|p:P|{let c:[i64;3]=std::array::from_fn(|m|((p[m]-O[m])/G).floor() as i64);(0..3).all(|m|c[m]>=0&&c[m]<N[m] as i64)&&oc[id([c[0] as usize,c[1] as usize,c[2] as usize])]};
 let sp=|p:P,q:P|len(add(p,q,-1.));let low=[[-55.,41.,70.],[-56.,-39.,57.]];
 // wall by direction
 let mut tb=vec![2.5;NT*NF];for i in 0..NF{for j in 0..NT{let u=dir(j as f64/NT as f64*std::f64::consts::TAU,i as f64/(NF as f64-1.)*std::f64::consts::PI);let(mut lo,mut hi)=(5.,110.);for _ in 0..40{let m=(lo+hi)/2.;if sk(add(C0,u,m))<0.{lo=m}else{hi=m}}let s=add(C0,u,lo);let g=norm(std::array::from_fn(|k|{let mut a=s;let mut c=s;a[k]+=0.1;c[k]-=0.1;raw(a)-raw(c)}));
  let mut w=2.5f64;for(q,r)in[(low[0],14.),(low[1],14.),([20.,44.,121.],14.),([17.,50.,88.],12.),([17.,-46.,124.],10.)]{w=w.min(1.85+((sp(s,q)-r)/6.).clamp(0.,1.)*0.65)}
  let mut want=0f64;if s[2]>66.&&s[1]> -6.{want=want.max(6.*((30.-(s[0]-17.).abs())/6.).clamp(0.,1.)*((s[2]-66.)/6.).clamp(0.,1.)*((s[1]+6.)/6.).clamp(0.,1.))}for q in low{want=want.max(6.*((28.-sp(s,q))/6.).clamp(0.,1.))}
  let mut d=0.5;while d<want+0.01&&!hit(add(s,g,-d)){d+=0.1}d-=0.1;tb[i*NT+j]=w.max(d.min(want));}}
 let er=|t:&Vec<f64>,r:i64,mean:bool|{let mut o=t.clone();for i in 0..NF as i64{let rj=((r as f64/((i as f64/(NF as f64-1.)*std::f64::consts::PI).sin().max(0.1))).ceil() as i64).min(30);for j in 0..NT as i64{let(mut m,mut s,mut c)=(9e9f64,0.,0.);for x in -r..=r{let y=(i+x).clamp(0,NF as i64-1);for z in -rj..=rj{let v=t[(y as usize)*NT+(j+z).rem_euclid(NT as i64) as usize];m=m.min(v);s+=v;c+=1.}}o[i as usize*NT+j as usize]=if mean{s/c}else{m}}}o};
 let e=er(&tb,2,false);let sm=er(&er(&e,1,true),1,true);let big=sm.iter().filter(|v|**v>3.).count();eprintln!("directions over 3 mm {big}, thickest {:.2}, thinnest {:.2}",sm.iter().cloned().fold(0.,f64::max),sm.iter().cloned().fold(9.,f64::min));
 let f=|p:P|sk(p)+look(&sm,p);
 let ray=|z:f64,t:f64|->f64{let h=|r:f64|f([CX+r*t.cos(),r*t.sin(),z]);if h(0.05)>0.{return 0.}let(mut a,mut b)=(0.05,0.05);while h(b)<0.&&b<95.{a=b;b+=0.5}for _ in 0..40{let m=(a+b)/2.;if h(m)<0.{a=m}else{b=m}}(a+b)/2.};
 let ring=|z:f64|->Vec<f64>{(0..n).map(|i|ray(z,i as f64/n as f64*std::f64::consts::TAU)).collect()};
 let ext=|s:f64|{let(mut lo,mut hi)=(90.,90.+s*80.);for _ in 0..50{let m=(lo+hi)/2.;if f([CX,0.,m])<0.{lo=m}else{hi=m}}lo};let(z0,z1)=(ext(-1.),ext(1.));
 let mut zs=vec![(z0+0.01,ring(z0+0.01))];loop{let(z,r)=zs.last().unwrap().clone();if z>=z1-0.006{break}let mut h=st;loop{let zz=(z+h).min(z1-0.005);let q=ring(zz);let m=r.iter().zip(&q).map(|(a,b)|(a-b).abs()).fold(0.,f64::max);if m<=st*1.2||h<0.03{zs.push((zz,q));break}h*=0.7}}
 let mut o=format!("[pub let {} #[\n",a[7]);for(z,r)in &zs{o+=&format!("  #[{:.3} #[",z);for(i,q)in r.iter().enumerate(){let t=i as f64/n as f64*std::f64::consts::TAU;let c=|v:f64|format!("{:.3}",if v.abs()<5e-4{0.}else{v});o+=&format!("{}{} {}",if i>0{" "}else{""},c(CX+q*t.cos()),c(q*t.sin()))}o+="]]\n"}o+="]]\n";std::fs::write(&a[6],o).unwrap();eprintln!("z {z0:.2} .. {z1:.2}, {} rings",zs.len())}
