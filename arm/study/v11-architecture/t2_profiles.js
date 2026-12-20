const rad=a=>a*Math.PI/180;
function arc(cx,cy,r,a0,a1,n){const o=[];for(let i=0;i<=n;i++){const a=rad(a0+(a1-a0)*i/n);o.push([cx+r*Math.cos(a),cy+r*Math.sin(a)]);}return o;}
function interp(P){return x=>{if(x<=P[0][0])return P[0][1];for(let i=1;i<P.length;i++){if(x<=P[i][0]){const t=(x-P[i-1][0])/(P[i][0]-P[i-1][0]);const s=(1-Math.cos(Math.PI*t))/2;return P[i-1][1]+(P[i][1]-P[i-1][1])*s;}}return P[P.length-1][1];};}
function link(top,bot,x0,xe,rI,aT,aB,cx){const r0=top(x0),xt=xe+rI*Math.cos(rad(aT));let p=[];for(let i=0;i<=40;i++){const x=x0+(xt-x0)*i/40;p.push([x,top(x)]);}
p=p.concat(arc(xe,0,rI,aT,aB,40));for(let i=0;i<=30;i++){const x=cx-(cx-x0)*i/30;p.push([x,-bot(x)]);}return p.concat(arc(x0,0,r0,270,90,48));}
function knobLink(rf,x0,xe){let p=[];for(let i=0;i<=30;i++){const x=x0+(xe-x0)*i/30;p.push([x,rf(x)]);}for(let i=0;i<=30;i++){const x=xe-(xe-x0)*i/30;p.push([x,-rf(x)]);}return p.concat(arc(x0,0,rf(x0),270,90,48));}
function pip(pt,P){let c=false;for(let i=0,j=P.length-1;i<P.length;j=i++){const a=P[i],b=P[j];if((a[1]>pt[1])!==(b[1]>pt[1])&&pt[0]<(b[0]-a[0])*(pt[1]-a[1])/(b[1]-a[1])+a[0])c=!c;}return c;}
function sweep(Par,ex,Ch,max){max=max||178;const P=Par.map(q=>[q[0]-ex,q[1]]);const Ps=P.filter((_,i)=>i%2==0);const out={};
for(const s of [1,-1]){let a=0;while(a<max){const b=a+2,c=Math.cos(rad(s*b)),n=Math.sin(rad(s*b));const Q=Ch.map(q=>[q[0]*c-q[1]*n,q[0]*n+q[1]*c]);
let hit=false;for(let i=0;i<Q.length&&!hit;i+=2)if(pip(Q[i],P))hit=true;for(let i=0;i<Ps.length&&!hit;i++)if(pip(Ps[i],Q))hit=true;if(hit)break;a=b;}out[s]=a;}return out;}
function shapes(o){o=o||{};const aT=o.aT||115,aB=o.aB||185;
const ut=interp([[0,0.71],[0.7,0.66],[1.6,0.63],[2.75,0.62]]),ub=interp([[0,0.71],[0.5,0.64],[1.5,0.55],[2.0,0.47]]);
const fr=interp([[0,0.57],[0.66,0.40],[1.15,0.45],[1.6,0.38],[1.8,0.40]]);
const wr=interp([[0,0.40],[0.42,0.27],[0.62,0.31]]);
const COL=[...arc(0,0,0.76,283,257,24),[-0.42,-0.86],[0.42,-0.86]];
return {UP:link(ut,ub,0,3.0,0.60,aT,aB,2.0),FO:link(fr,fr,0,2.0,0.42,aT,aB,1.55),WR:knobLink(wr,0,0.62),COL};}
if(typeof module!=='undefined'&&require.main===module){for(const [aT,aB] of [[115,185],[110,182],[120,180]]){const P=shapes({aT,aB});
const s=sweep(P.COL,0,P.UP,182),e=sweep(P.UP,3,P.FO),w=sweep(P.FO,2,P.WR);
console.log('lip',aT,aB,'| shoulder',-s[-1],'..',s[1],'| elbow -'+e[-1]+'/+'+e[1],'| wrist -'+w[-1]+'/+'+w[1]);}}
if(typeof module!=='undefined')module.exports={shapes};
