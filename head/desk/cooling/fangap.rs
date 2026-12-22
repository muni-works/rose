// How much the narrow gaps under and over the 50 x 50 x 10 fan cost: g1 to the nod motor under it, g2 to the chamber over it. Gap counted as a slit all round the part that is covered plus what stays open, in series with the rest. Formula only.
// Which fan and how much opening does the mini's head need, for any shape? Module at 20 W, 12 mm fins. Target: 47 W at the plug, 30 C room, dusty.
// Fan curves: straight line from the maker's largest pressure to largest flow, 85 % of the pressure, 92 % of the flow (as in heat20.rs). Dust: the foam's resistance times 4. Everything calculated.
const RHO:f64=1.13;const CP:f64=1007.;const M:f64=1e-6;
fn bis(mut lo:f64,mut hi:f64,f:impl Fn(f64)->f64)->f64{for _ in 0..80{let m=(lo+hi)/2.;if f(m)>0.{hi=m}else{lo=m}}(lo+hi)/2.}
struct Fan{n:&'static str,v:f64,p:f64,db:f64,r:f64}
struct Sink{h:f64,ar:f64,by:f64}// fin channels, open area of the fan beside the fins
fn sink(h:f64,r:f64,open:f64)->Sink{let d=20.0f64;Sink{h,ar:2.*57.*1.6/2.2*h,by:open*2.*r*r*((d/r).acos()-(d/r)*(1.-(d/r).powi(2)).sqrt())}}
fn res(f:&Sink,v:f64)->f64{let(h,l)=(f.h,40.0f64);let dh=2.*1.6*h/(1.6+h)*1e-3;let re=RHO*v/(f.ar*M)*dh/1.9e-5;let xs=(l/2.*1e-3)/(dh*re*0.71);let nu=(4.5f64.powi(3)+(1.85*xs.powf(-1./3.)).powi(3)).powf(1./3.);let s=(57./2.2*2.*h*l+57.*1.6/2.2*l)*M;let g=nu*0.027/dh*s*0.95;let mc=RHO*CP*v;1./(mc*(1.-(-g/mc).exp()))}
// a: inlet = outlet mm2, foam mm2, dirt: times the foam's clean resistance, k: loss of the turns
fn drop(f:&Sink,v:f64,a:f64,foam:f64,dirt:f64,k:f64)->f64{RHO/2.*(2.*(v/(0.62*a*M)).powi(2)+3.*(v/((f.ar+f.by)*M)).powi(2)+3.3*dirt*(v/(foam*M)).powi(2)+k*(v/(a*M)).powi(2))}
fn flow(fan:&Fan,sp:f64,f:&Sink,a:f64,foam:f64,dirt:f64,k:f64)->f64{bis(0.,fan.v*1e-3*sp,|v|drop(f,v,a,foam,dirt,k)-0.85*fan.p*sp*sp*(1.-v/(fan.v*1e-3*sp)/0.92))}
fn hot(f:&Sink,v:f64,rc:f64,plug:f64)->(f64,f64){let rr=rc/(1.-rc);let t=plug/(RHO*CP*v);(t*(1.+rr),t*(0.5+rr)+20.*(res(f,v*f.ar/(f.ar+f.by))+0.35))}// air at the fan and module outside, above the room
fn room(f:&Sink,v:f64,rc:f64,plug:f64)->f64{let(a,m)=hot(f,v,rc,plug);(55.-a).min(75.-m)}
fn cell(v:f64,plug:f64)->f64{let pi=std::f64::consts::PI;let am=pi*0.057*0.051+pi*0.0285f64.powi(2);let hc=pi*0.0216*0.065*10.;5.*(plug+3.2)/33.*1.43e-3/v+0.6*1.46/(9.*am)*0.023/(hc+0.023)}
// Noctua NF-A6x15 lying flat between nod motor and cells. In through the opening round the neck (about 2,000 mm2), out under the back edge (1,050).
// Same path as flatair.rs (in round the neck 2,000 mm2, out under the back edge 1,050), other fans. Two fans side by side count as twice the flow.
fn main(){let base=1./2000.0f64.powi(2)+1./1050.0f64.powi(2);let fan=Fan{n:"50x10 Sunon",v:6.513,p:37.4,db:30.7,r:24.};let f=sink(12.,28.,0.25);
 // fan's open face 1,650 mm2 (48 circle less hub 14 r). Below: cylinder r 23 over the whole width, slit front and back widens fast, taken 10 mm in from the edge. Above: chamber covers 32 of 50 mm, 18 mm strip stays open but only half counts.
 for (g1,g2) in [(99.0f64,99.0f64),(4.,3.),(3.5,3.5),(2.5,8.5),(5.,6.),(6.,10.),(10.,10.),(13.,7.)]{let low=(2.*50.*(g1+23.-(23.0f64.powi(2)-15.0f64.powi(2)).sqrt())).min(1650.);let up=(g2*(2.*32.+50.)+0.5*18.*48.).min(1650.);let a=(2./(base+1./low.powi(2)+1./up.powi(2))).sqrt();let mut o=format!("gap below {g1}, above {g2}: slits {low:.0} and {up:.0} mm2;");
  for (w,k,rc,q,d) in [("clean",3.0f64,0.05f64,1.0f64,1.0f64),("dirty",3.0,0.05,1.0,4.0),("harsh",4.5,0.10,0.75,4.)]{let v=flow(&fan,1.,&f,a,2000.,d,k)*q;o+=&format!(" {w} {:.2} l/s, warmest room at 36 W {:.0}, 47 W {:.0};",v*1e3,room(&f,v,rc,36.2),room(&f,v,rc,47.4))}println!("{o}")}}
