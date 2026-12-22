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
fn main(){let l=1./3600.;println!("speed needed (x rated fan), dBA, at nominal flow | with -25% flow. plate + sheet design, 10% recirculated");
 for (n,vm,pm,db,du,rs,v0,ps,cases) in [("mini",3.78e-3,47.3,27.3,5e-4,1.6,1.5e-3,0.0,vec![("15 W mode, trimmed board, 32 W",15.,32.),("15 W mode, 36 W",15.,36.),("20 W mode, 42 W",20.,42.),("idle, 16 W",5.,16.),("idle trimmed, 12 W",4.,12.)])]{for (m,p,q) in cases{for (ai,ao) in if n=="pro"{vec![(900.,1450.),(1150.,1450.),(1400.,1450.),(2000.,1500.),(2800.,1500.)]}else{vec![(630.,800.),(1000.,800.)]}{let mut o=String::new();for kf in [0.,6.]{for k in [1.0,0.75]{let mut sp=0.2;loop{let f=F{name:"",vmax:vm*sp,pmax:pm*sp*sp};let v=flow(&f,ai*1e-6,ao*1e-6,du,kf)*k;let c=RHO*CP*v;let h=(q-ps)/c;let ex=TA+h*1.111;let face=TA+h*0.611+p*rs*(v0/v).powf(0.4);if ex<=55.&&face<=75.{o+=&format!(" {:.2}x {:.0} dBA ({:.1} L/s)",sp,db+50.*sp.log10(),v*1e3);break}sp+=0.05;if sp>4.{o+=" none";break}}o+=if k==1.0{" |"}else{""}}o+=if kf==0.{"  || filter:"}else{""}}println!("{n} {m} intake {ai} out {ao}:{o}")}}}}
