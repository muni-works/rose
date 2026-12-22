// first-order steady head cooling: closed shell, metal spreader, ducted fan, both. Room 35 C. SI units, temperatures in C.
static mut RT:f64=35.0;const RHO:f64=1.13;const CP:f64=1007.;const SB:f64=5.67e-8;
fn hout(ts:f64,d:f64)->f64{let tf=(ts+unsafe{RT})/2.+273.15;let dt=(ts-unsafe{RT}).abs().max(0.05);let nu=1.7e-5*(tf/310.).powf(1.7);let k=0.0268*(tf/310.);let pr:f64=0.71;let ra=9.81/tf*dt*d.powi(3)/(nu*nu)*pr;let n=2.+0.589*ra.powf(0.25)/(1.+(0.469/pr).powf(9./16.)).powf(4./9.);let(a,b)=(ts+273.15,unsafe{RT}+273.15);n*k/d+0.9*SB*(a*a+b*b)*(a+b)}
fn bis(mut lo:f64,mut hi:f64,f:impl Fn(f64)->f64)->f64{for _ in 0..80{let m=(lo+hi)/2.;if f(m)>0.{hi=m}else{lo=m}}(lo+hi)/2.}
struct H{name:&'static str,a:f64,d:f64,wall:f64,sb:f64}// skin area incl. base, diameter, wall, area of board that radiates/convects
// heat through skin when inside air is ti; hin covers convection + radiation inside
fn skin(h:&H,ti:f64,hin:f64)->(f64,f64){let k=0.2;let ts=bis(unsafe{RT},ti.max(unsafe{RT}+0.001),|ts|hout(ts,h.d)*(ts-unsafe{RT})-(ti-ts)/(1./hin+h.wall/k));(h.a*hout(ts,h.d)*(ts-unsafe{RT}),ts)}
fn closed(h:&H,p:f64,hin:f64)->(f64,f64){let ti=bis(unsafe{RT},500.,|t|skin(h,t,hin).0-p);(ti,skin(h,ti,hin).1)}
struct F{name:&'static str,vmax:f64,pmax:f64}
// flow where fan curve (straight line, 85% of data sheet) meets vents + duct
fn flow(f:&F,ain:f64,aout:f64,duct:f64,kf:f64)->f64{bis(0.,f.vmax,|v|{let s=RHO/2.*((v/(0.62*ain)).powi(2)+(v/(0.62*aout)).powi(2)+3.0*(v/duct).powi(2)+kf*(v/ain).powi(2));s-0.85*f.pmax*(1.-v/f.vmax/0.92)})}
// Mini, the ONE room table: air, module and cells together, for a given intake area. Fan at rated speed, all open areas in mm2.
// usage: airtable [intake ...]. Outlet 1280 (round grille) or 494 (low band, squeezed through 540). Cell limit 48 C, hottest cell beside the yaw motor.
fn main(){let mu=1.9e-5;let ka=0.027;let h=4.0f64;let l=40.0f64;let area=2.*57.*1.6/2.2*h;let r=24.0f64;let d=l/2.;let over=2.*r*r*((d/r).acos()-(d/r)*(1.-(d/r).powi(2)).sqrt());let du=area+over;let share=area/du;
 let res=|v:f64|{let a=area*1e-6;let dh=2.*1.6*h/(1.6+h)*1e-3;let u=v/a;let re=RHO*u*dh/mu;let xs=(l/2.*1e-3)/(dh*re*0.71);let nu=(4.5f64.powi(3)+(1.85*xs.powf(-1./3.)).powi(3)).powf(1./3.);let s=(57./2.2*2.*h*l+57.*1.6/2.2*l)*1e-6;let g=nu*ka/dh*s*0.95;let mc=RHO*CP*v;1./(mc*(1.-(-g/mc).exp()))};
 let f=F{name:"",vmax:6.513e-3,pmax:37.4};
 // filter foam: 6 velocity heads on its own area, 2727 mm2 unless foam=... is given (that is 0.82 heads on 1008 mm2 of holes)
 let fa:f64=std::env::args().skip(1).find_map(|s|s.strip_prefix("foam=").map(|v|v.parse().unwrap())).unwrap_or(2727.);let q0=|ai:f64,ao:f64,fa:f64|flow(&f,ai*1e-6,ao*1e-6,du*1e-6,6.*(ai/fa).powi(2));let q=|ai:f64,ao:f64|q0(ai,ao,fa);let vref=q0(1008.,1280.,2727.);
 // motor beside the leg, yawheat.rs middle guesses, slow motion without a break
 let pi=std::f64::consts::PI;let motor={let am=pi*0.057*0.051+pi*0.0285f64.powi(2);let hc=pi*0.0216*0.065*10.;1.46/(9.*am)*0.023/(hc+0.023)};
 println!("motor adds {motor:.1} K to the cell beside it; flow at 1008/1280: {:.2} l/s",vref*1e3);
  // the most the whole head may draw from the battery without a time limit, for a given room. Module 10 W up to 36 W of load, 15 W at 41 W and above, in between by line
 for (n,ai,fa,sp) in [("slots 1,067, foam 900 of 1,768 working",1067.0f64,900.0f64,1.0f64),("same, foam 1,200",1067.,1200.,1.),("all the foam, 1,768",1067.,1768.,1.),("foam 1,768, fan 25% stronger",1067.,1768.,1.25)]{let g=F{name:"",vmax:6.513e-3*sp,pmax:37.4*sp*sp};println!("{n}");
  for k in [1.0f64,0.75]{let v=flow(&g,ai*1e-6,1280e-6,du*1e-6,6.*(ai/fa).powi(2))*k;print!("  air x{k}: ");for t0 in [25.0f64,30.,35.]{for (cn,ro) in [("new",30.0f64),("aged",45.)]{for (mn,mt) in [("slow motion",motor),("still",motor*0.6)]{let mut l=60.0f64;loop{let q=l-8.;let p=if l>=41.{15.}else{10.+(l-36.).max(0.)};let rr=0.05/0.95;let t=(q-3.2)/(RHO*CP*v);let air=(55.-t*(1.+rr)).min(75.-t*(0.5+rr)-p*(res(v*share)+0.35));let cell=48.-(5.*q/33.*vref/v+0.2286*ro*(l/41.).powi(2))-mt;if air.min(cell)>=t0||l<9.{break}l-=0.1}print!("{t0:.0} C {cn} {mn} {l:.0} W; ")}}}println!()}}}
