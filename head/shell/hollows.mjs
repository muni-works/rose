// The two shallow hollows on the shell's inside, where a hard push brings it closest to the computer, as lines for shell-front.loon and shell-rear.loon: node hollows.mjs
const nor=a=>{const l=Math.hypot(...a);return a.map(v=>v/l)},x=(a,c)=>[a[1]*c[2]-a[2]*c[1],a[2]*c[0]-a[0]*c[2],a[0]*c[1]-a[1]*c[0]],f=v=>(Math.abs(v)<5e-7?0:v).toFixed(5);
// p on the inner face, n inward, deep, from..to along the shell forward, bow radius
const cut=(p,n0,deep,a,b,r)=>{const n=nor(n0),k=n[0],u=nor([1-k*n[0],-k*n[1],-k*n[2]]),v=x(n,u),pts=[];for(let i=-6;i<=6;i++){const t=i/6*Math.asin(9/r);pts.push([r*Math.sin(t),-deep+r*(1-Math.cos(t))])}pts.push([9,6],[-9,6]);const o=p.map((c,i)=>c+u[i]*a);
 return`[extrude ${u.map(c=>f(c*(b-a))).join(' ')} [sketch ${o.map(f).join(' ')} ${v.map(f).join(' ')} ${n.map(f).join(' ')} #[[polygon #[${pts.map(q=>q.map(f).join(' ')).join(' ')}]]]]]`};
console.log('[let hollow '+cut([22.9,44.95,122],[-.20,-.925,-.32],.45,-3,6,32)+']\n[let hollow '+cut([-2.3,-46.1,124.7],[.03,.93,-.35],.3,-5.5,5.5,20)+']')
