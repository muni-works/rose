// first-order steady head cooling: closed shell, metal spreader, ducted fan, both. Room 35 C. SI units, temperatures in C.
const TA:f64=35.0;const RHO:f64=1.13;const CP:f64=1007.;const SB:f64=5.67e-8;
fn hout(ts:f64,d:f64)->f64{let tf=(ts+TA)/2.+273.15;let dt=(ts-TA).abs().max(0.05);let nu=1.7e-5*(tf/310.).powf(1.7);let k=0.0268*(tf/310.);let pr:f64=0.71;let ra=9.81/tf*dt*d.powi(3)/(nu*nu)*pr;let n=2.+0.589*ra.powf(0.25)/(1.+(0.469/pr).powf(9./16.)).powf(4./9.);let(a,b)=(ts+273.15,TA+273.15);n*k/d+0.9*SB*(a*a+b*b)*(a+b)}
fn bis(mut lo:f64,mut hi:f64,f:impl Fn(f64)->f64)->f64{for _ in 0..80{let m=(lo+hi)/2.;if f(m)>0.{hi=m}else{lo=m}}(lo+hi)/2.}
struct H{name:&'static str,a:f64,d:f64,wall:f64,sb:f64}// skin area incl. base, diameter, wall, area of board that radiates/convects
// heat through skin when inside air is ti; hin covers convection + radiation inside
fn skin(h:&H,ti:f64,hin:f64)->(f64,f64){let k=0.2;let ts=bis(TA,ti.max(TA+0.001),|ts|hout(ts,h.d)*(ts-TA)-(ti-ts)/(1./hin+h.wall/k));(h.a*hout(ts,h.d)*(ts-TA),ts)}
fn closed(h:&H,p:f64,hin:f64)->(f64,f64){let ti=bis(TA,500.,|t|skin(h,t,hin).0-p);(ti,skin(h,ti,hin).1)}
struct F{name:&'static str,vmax:f64,pmax:f64}
// flow where fan curve (straight line, 85% of data sheet) meets vents + duct
fn flow(f:&F,ain:f64,aout:f64,duct:f64,kf:f64)->f64{bis(0.,f.vmax,|v|{let s=RHO/2.*((v/(0.62*ain)).powi(2)+(v/(0.62*aout)).powi(2)+3.0*(v/duct).powi(2)+kf*(v/ain).powi(2));s-0.85*f.pmax*(1.-v/f.vmax/0.92)})}
fn main(){let l=1.;let _=l;println!("fan needed for the mini, 40x40: vents, filter over 3x the intake area, 25% of airflow lost, running at 80%");
 for (m,p,q) in [("all on 36 W",15.,36.),("parts off 32 W",15.,32.)]{for ps in [0.,3.2]{for (ai,ao) in [(630.,800.),(1000.,800.),(1300.,1100.),(1600.,1400.)]{let kf=6./9.;let mut sp=0.3;loop{let f=F{name:"",vmax:3.78e-3*sp,pmax:47.3*sp*sp};let v=flow(&f,ai*1e-6,ao*1e-6,6e-4,kf)*0.75;let c=RHO*CP*v;let h=(q-ps)/c;if TA+h*1.111<=55.&&TA+h*0.611+p*1.6*(1.5e-3/v).powf(0.4)<=75.{let vv=v/0.75;println!("{m}{} vents {ai}/{ao}: duty {:.2} L/s delivered ({:.1} CFM through the fan) at {:.0} Pa; fan rating to run it at 80%: {:.1} CFM, {:.0} Pa",if ps>0.{" with sheet"}else{""},v*1e3,vv*2118.9,0.85*47.3*sp*sp*(1.-vv/(3.78e-3*sp)/0.92),8.*sp/0.8,47.3*sp*sp/0.64);break}sp+=0.02}}}}}
