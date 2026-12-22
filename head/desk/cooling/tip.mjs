const g=9.81,ro=7.85e-6,rad=Math.PI/180
const disc=R=>{const P=[[0,R-10],[1,R-9.5],[9,R-1.2],[10.5,R],[17,R],[20,R-3]];let V=0;for(let i=0;i<5;i++){const r=(P[i][1]+P[i+1][1])/2;V+=Math.PI*r*r*(P[i+1][0]-P[i][0])}return(V-Math.PI*38*38*17-80*30*13)*ro}
const off=n=>-8*Math.cos(n*rad)+44*Math.sin(n*rad) // balance point from neck axis, + = forward
console.log('offset 27 down',off(27).toFixed(1),'13 back',off(-13).toFixed(1))
for(const D of[184,196,200,204,208])for(const[n,mh]of[['light',.685],['expected',.916],['heavy',1.25]]){const R=D/2,f=R-10,b=disc(R),o=Math.max(Math.abs(off(27)),Math.abs(off(-13))),M=g*((b+.25)*f+mh*(f-o))/1000,all=b+.25+mh;console.log(D,n,'disc',b.toFixed(2),'all',all.toFixed(2),'level',(g*((b+.25)*f+mh*(f-8))/1000/.205).toFixed(1),'worst N at crown',(M/.205).toFixed(1),'cable straight up at rim',(M/(R+f)*1000).toFixed(0),'slides at (mu .5)',(all*g*.5).toFixed(0))}
