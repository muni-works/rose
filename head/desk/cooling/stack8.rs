use std::convert::TryInto;
const S0:f64=-28.3;
fn main(){let b=std::fs::read(std::env::args().nth(1).unwrap()).unwrap();let n=(b.len()-84)/50;let(y0,z0,st,ny,nz)=(-45.,37.,0.5,181usize,231usize);let mut f=vec![99f64;ny*nz];
for i in 0..n{let o=84+i*50+12;let g=|k:usize|f32::from_le_bytes(b[o+k*4..o+k*4+4].try_into().unwrap()) as f64;let t=[[g(0),g(1),g(2)],[g(3),g(4),g(5)],[g(6),g(7),g(8)]];if t.iter().all(|p|p[0]>S0){continue}
 let mn=|k:usize|t.iter().map(|p|p[k]).fold(9e9,f64::min);let mx=|k:usize|t.iter().map(|p|p[k]).fold(-9e9,f64::max);
 let(a,c)=(((mn(1)-y0)/st).ceil().max(0.),((mx(1)-y0)/st).floor().min(ny as f64-1.));let(e,h)=(((mn(2)-z0)/st).ceil().max(0.),((mx(2)-z0)/st).floor().min(nz as f64-1.));if c<0.||h<0.{continue}
 let d=(t[1][1]-t[0][1])*(t[2][2]-t[0][2])-(t[2][1]-t[0][1])*(t[1][2]-t[0][2]);if d.abs()<1e-9{continue}
 for yi in a as usize..=c as usize{for zi in e as usize..=h as usize{let(y,z)=(y0+yi as f64*st,z0+zi as f64*st);let u=((y-t[0][1])*(t[2][2]-t[0][2])-(t[2][1]-t[0][1])*(z-t[0][2]))/d;let v=((t[1][1]-t[0][1])*(z-t[0][2])-(y-t[0][1])*(t[1][2]-t[0][2]))/d;if u< -1e-6||v< -1e-6||u+v>1.+1e-6{continue}let x=t[0][0]+u*(t[1][0]-t[0][0])+v*(t[2][0]-t[0][0]);if x>S0{continue}let dep=S0-x;if z<72.&&dep<24.&&y.abs()<41.{continue}let q=&mut f[yi*nz+zi];if dep<*q{*q=dep}}}}
let at=|y:f64,z:f64|f[((y-y0)/st).round() as usize*nz+((z-z0)/st).round() as usize];
for (hw,r) in [(20.0f64,0.0f64),(20.,3.),(25.,0.),(25.,3.)]{println!("fan {}x{} corner radius {r}",2.*hw,2.*hw);for zc in [84.,87.,90.,92.,94.]{let(mut m,mut per,mut k)=(99f64,0.,0.);let mut y:f64=-hw;while y<=hw{let mut z:f64=-hw;while z<=hw{let(cy,cz)=((y.abs()-(hw-r)).max(0.),(z.abs()-(hw-r)).max(0.));if cy.hypot(cz)<=r+1e-9||r==0.{let d=at(y,zc+z);m=m.min(d);if y.abs()>hw-0.3||z.abs()>hw-0.3{per+=d;k+=1.}}z+=0.5}y+=0.5}
 print!("  z {zc}: corner {m:.1}, edge mean {:.1} |",per/k);for fin in [4.,5.,6.]{let end=16.7+2.+fin+10.;print!(" fins {fin}: ends {end:.1}, left {:.1}, after tol {:.1}, side gap area {:.0} |",m-end,m-end-1.7,8.*hw*(per/k-end))}println!()}}}
