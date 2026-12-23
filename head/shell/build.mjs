// joins the agreed shape (../desk/cooling/headears.rs) with rings.rs or check.rs into one program: node build.mjs rings|check out.rs
import fs from'fs';const [,,what,out]=process.argv,here=import.meta.dirname;let s=fs.readFileSync(here+'/../desk/cooling/headears.rs','utf8');
const a=" if p[0]< -60.&&BK.get().b>5.";if(s.split(a).length!==2)throw 'shape file changed';s=s.replace(a," if SK.load(std::sync::atomic::Ordering::Relaxed){return(d,0)}\n"+a).replace(/fn main\(\)\{[\s\S]*?(?=\nfn headonly)/,'');
s+=`
static SK:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(true);
fn setup(){LV.store(5,std::sync::atomic::Ordering::Relaxed);EAR.store(3,std::sync::atomic::Ordering::Relaxed);BK.set(S{b:0.,c:0.,w:0.,n:6.,e:57.});}
fn raw(p:P)->f64{map(HO,90.,p).0}
fn sk(p:P)->f64{let d=raw(p);let g:P=std::array::from_fn(|k|{let mut a=p;let mut c=p;a[k]+=0.05;c[k]-=0.05;(raw(a)-raw(c))/0.1});d/len(g).max(0.2)}
`+fs.readFileSync(`${here}/${what}.rs`,'utf8');fs.writeFileSync(out,s)
