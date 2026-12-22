// Mini: how warm does the RS00 yaw motor get beside the battery legs, and what does it add to the cells there? Steady state, first order.
// From RobStride's RS00 manual 260713: 1.48 N.m/Arms, standby 18 mA at 48 V at most, no-load current 0.5 Arms (at full speed), and
// the 3.6 N.m it holds without a time limit on a 90 x 85 mm plate (shared/robstride.loon) with a 145 C winding limit in 25 C.
// GUESSED: heat at that limit 13-19-25 W, friction current when turning slowly 0.15-0.3-0.5 Arms (0.5 is the manual's figure at full speed), air 4-5-8 K above the room beside the motor, 14-9-7 W/m2K on the housing, no heat into the neck.
fn main(){let pi=std::f64::consts::PI;let area=pi*0.057*0.051+pi*0.0285f64.powi(2);let g=9.81;
 let lean=1.36*g*0.014*(45f64).to_radians().sin();println!("yaw torque, heaviest mini head (minimass.rs) 1.36 kg, 14 mm off the axis, leaning 45 deg: {lean:.2} N.m; lying flat {:.2}",1.36*g*0.014);
 // still air in the gap between housing (r 28.5) and holder (r 10.8), centres 40.83 apart, 65 long, plus radiation
 let d=(23.9f64.powi(2)+33.1f64.powi(2)).sqrt();let s=2.*pi*0.065/((d*d-28.5f64.powi(2)-10.8f64.powi(2))/(2.*28.5*10.8)).acosh();let link=0.027*s+0.2*pi*0.0216*0.065*0.9*6.3;
 println!("gap {:.1} mm, heat link motor to holder {:.3} W/K, of which radiation {:.3}",d-39.3,link,link-0.027*s);
 for (n,q36,air,h,fr) in [("kind guesses",13.0f64,4.0f64,14.0f64,0.15f64),("middle",19.,5.,9.,0.3),("harsh",25.,8.,7.,0.5)]{println!("{n}:");for (m,i) in [("standing still, no load",0.0f64),("holding a leaning head",0.19/1.48),("slow motion all the time",0.19/1.48+fr)]{let p=0.864+q36*(i/(3.6/1.48)).powi(2);let hc=pi*0.0216*0.065*(h+1.);for (t,ga,lk) in [("bare",0.0f64,link),("sheet in the gap",0.,link*0.65),("aluminium plate, 60 cm2 a side",0.012*h*0.8,link)]{let up=p/(h*area+ga);println!("  {m}, {t}: {p:.1} W, housing {:.0} C in a 25 C room, {:.0} C in 35 C; cell beside it +{:.1} K",25.+air+up,35.+air+up,up*lk/(hc+lk))}}}}
