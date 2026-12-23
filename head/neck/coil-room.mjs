// how far could the neck turn with a coil inside the outside as agreed? and what each saving buys
const foot=z=>{const Z=[0,2.5,5.5,11],B=[37.5,36.6,34.9,31.2];let i=0;while(z>Z[i+1])i++;return B[i]+(z-Z[i])/(Z[i+1]-Z[i])*(B[i+1]-B[i])}
const need=(turn,inner,wall,t,air)=>{let b=99,N;const h=turn/720;for(let n=h+.3;n<6;n+=.05){const a=inner+t*(n+h)/2,o=a*(n+h)/(n-h)+t*(n-h)/2+wall+air;if(o<b){b=o;N=n}}return[b,N]}
for(const[n,inner,wall,t,air,top]of[['chosen wires, wall 1.6, inside 24.4',24.4,1.6,2.007,.5,5.1],['wall 1.2, inside 23.4',23.4,1.2,2.007,.5,5.1],['  and only two thick wires, rest 26 gauge',23.4,1.2,2.007,.5,4.5],['  and air 0.3',23.4,1.2,2.007,.3,4.5]]){let T=0;while(T<260&&need(T+1,inner,wall,t,air)[0]<=foot(top))T++
 const[o,N]=need(190,inner,wall,t,air);console.log(`${n}: needs ${o.toFixed(1)} at ${top} up, is ${foot(top).toFixed(1)}; as agreed it could turn ±${(T/2).toFixed(0)}; ${N.toFixed(1)} turns`)}
