use std::fs;
// gap from the fan's outer face to the inside of the shell (lining, from the Loon numbers). usage: fangap mini|pro
fn main(){let mini=std::env::args().nth(1).unwrap()=="mini";let r=fs::read_to_string(format!("/tmp/skul-cooling/head/desk/loon/skul-{}-rings.loon",if mini{"mini"}else{"pro"})).unwrap();
let r:Vec<(f64,Vec<f64>)>=r.split("\n  #[").skip(1).map(|s|(s.split_whitespace().next().unwrap().parse().unwrap(),s.split("#[").nth(1).unwrap().split(']').next().unwrap().split_whitespace().map(|v|v.parse().unwrap()).collect())).collect();
let(cx,fx,face,half,z0)=if mini{(-14.,0.96,-61.0,25i32,65i32)}else{(-20.,0.962,-91.5,30,80)};
println!("rows z, columns |y|: inner wall behind the fan face (mm), then outer surface x at y 0");print!("      ");for y in (0..=half).step_by(5){print!("{y:>7}")}println!();
let mut z=z0-15;while z<=z0+2*half+5{let zz=z as f64;let k=(0..r.len()-1).find(|&k|r[k].0<=zz&&r[k+1].0>zz).unwrap();let f=(zz-r[k].0)/(r[k+1].0-r[k].0);let raw:Vec<f64>=(0..192).map(|q|r[k].1[q]*(1.-f)+r[k+1].1[q]*f).collect();
let rear=|y:f64,l:bool|->f64{let p=|i:usize|{let(x,y)=(raw[2*(i%96)],raw[2*(i%96)+1]);if l{(cx+fx*(x-cx),0.955*y)}else{(x,y)}};let mut b=1e9f64;for i in 0..96{let(a,c)=(p(i),p(i+1));if (a.1>y)!=(c.1>y){let t=(y-a.1)/(c.1-a.1);b=b.min(a.0+t*(c.0-a.0))}}b};
print!("z {z:>4}");for y in (0..=half).step_by(5){print!("{:>7.1}",face-rear(y as f64+0.01,true))}println!("   {:.1}",rear(0.01,false));z+=5}}
