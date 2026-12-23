// Which known boxes in the head lie in the shoulder's swept space, or in gryp's wished bracket room? Head frame, mm. Shoulder: revolved about the nod axis (x -5, z 50), 41 x 31, exponent 2.5, plus 2 air; in the head's frame it reaches up to 12.5 over the axis front and back. Motor r 23, half length 24, plus 1.
const B={ // [lo],[hi]; from fangap/neckcheck/floorfit/boardfit, guesses included
 'fan 50x50x10':[[-19.5,-26.5,78],[33.5,26.5,88]],'wall behind the power parts':[[-37,-41,54],[-22.5,1,104]],'second board':[[28,-20,45],[37,20,75]],'speaker':[[41,-14,55],[47,14,83]],
 'main board, new shape':[[-42.8,-38,63],[-37,38,124.5]],'ssd, new place':[[-37,5,63],[-32,27,93]],'tray with block':[[-19,-41,94],[9,41,126]],'cameras':[[12.5,12,95],[44,38,121]]}
const se=(r,y,a,b)=>Math.pow(r/a,2.5)+Math.pow(Math.abs(y)/b,2.5)
const inS=(x,y,z)=>{const d=z-50,r=Math.hypot(x+5,d);return d<=12.5&&se(r,y,43,33)<1||r<24&&Math.abs(y)<25}
const inB=(x,y,z)=>Math.abs(y)<=12.5&&x>=-20&&x<=10&&z>=73&&z<=90
for(const[n,[a,b]]of Object.entries(B)){let s=0,g=0,t=0,zm=-99;for(let x=a[0]+.5;x<b[0];x++)for(let y=a[1]+.5;y<b[1];y++)for(let z=a[2]+.5;z<b[2];z++){t++;if(inS(x,y,z)){s++;zm=Math.max(zm,z+.5)}if(inB(x,y,z))g++}console.log(n.padEnd(30),'in the shoulder',(100*s/t).toFixed(0)+' %'+(s?', up to z '+zm:''),'| in the bracket room',(100*g/t).toFixed(0)+' %')}
