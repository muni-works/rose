// Contact check of the head's ring: takes shared/hand/chuk-mate.rs and gives its pins and pads the nets of the head's plan. Writes ring-mate.rs.
// node ring-mate.mjs ../../../../shared/hand/chuk-mate.rs OUT.rs, then rustc -O. Run: ring-mate ARM_HALF.stl ../plate.stl PADS.stl [side play] [twist]. PINS=arm: the head on an arm by mistake
import fs from 'fs'
let s=fs.readFileSync(process.argv[2],'utf8');const r=(a,b)=>{if(s.split(a).length!==2)throw Error('not found once: '+a);s=s.replace(a,()=>b)}
r(' let pn=|p:usize|',String.raw` // nets of the head's ring by place, and of what stands under it: the neck (same plan) or, with PINS=arm, an arm
 let place=|n:&str|->&'static str{match n{"GND"=>"90in","EN"=>"90out","48V"=>"150in","MOT_A"=>"150out","CANH"=>"210in","CANL"=>"210out","T1N"=>"270in","T1P"=>"270out","STOP"=>"330in",_=>"330out"}};
 let ringnet=|n:&str|->&'static str{match place(n){"90in"|"90out"|"150out"=>"ground","150in"=>"motors+","270in"|"270out"=>"computer+","330in"=>"USB-","330out"=>"USB+",_=>"none"}};
 let onarm=std::env::var("PINS").map(|v|v=="arm").unwrap_or(false);
 let pinnet=|n:&str|->&'static str{if !onarm{ringnet(n)}else{match place(n){"90in"=>"ground","150in"=>"48V","210in"=>"CANH","210out"=>"CANL",_=>"none"}}};
 let pn=|p:usize|`)
r(String.raw`let(x,y)=(nm(k),pn(p));if x!=y{badv.insert(format!("{x} on {y}"));}v.push(if x==y{x}else{format!("{x} ON {y}")})`,String.raw`let(n,q)=(nm(k),pn(p));let(x,y)=(pinnet(&n),ringnet(&q));if x=="none"{continue}if x!=y{badv.insert(format!("{x} ({}) on {y}",place(&n)));}v.push(if x==y{place(&n).to_string()}else{format!("{} {x} ON {y}",place(&n))})`)
fs.writeFileSync(process.argv[3],s)
