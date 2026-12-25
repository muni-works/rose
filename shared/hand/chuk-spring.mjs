// Writes chuk-spring.loon: the leaf on one claw, free shape. x along the arm half's radius at the leaf's middle, z 0 on the claw's end lands.
// Blank is a ring piece (it has to follow the claw), arched along its length. Two small dimples stand in the claw's 0.6 deep relief and stop it from sliding along.
import fs from 'fs'
// node chuk-spring.mjs chuk-spring.loon .57 .4 10.5   and   node chuk-spring.mjs chuk-spring-high.loon .63 .45 10.4
const H=+(process.argv[3]??.57),D=+(process.argv[4]??.4),Y=+(process.argv[5]??10.5) // arch, dimple depth, half length of the drawn arc (cut off later; other values exported wrong, so measure after any change)
const R0=24.95,R1=28.1,HALF=19.2,L=17,T=.75 // radii, half angle (claw is 40 wide), span between the lands' inner thirds, thickness
const f=v=>+v.toFixed(5),RAD=Math.PI/180,k=8*H/(L*L+4*H*H),Rk=1/k // arch radius of the underside
const zu=y=>H-(Rk-Math.sqrt(Rk*Rk-y*y)),N=20
const up=[],lo=[];for(let i=0;i<=N;i++){const y=-Y+2*Y*i/N,z=zu(y),n=y/Rk;lo.push([y,Math.abs(y)>L/2?0:z]);up.push([y+T*n,(Math.abs(y)>L/2?0:z)+T*Math.sqrt(1-n*n)])}
const poly=P=>P.map(p=>`${f(p[0])} ${f(p[1])}`).join('  ')
const prof=[...lo,...up.reverse()]
const DA=14.3,dim=s=>{const x=26.5*Math.cos(DA*RAD),y=s*26.5*Math.sin(DA*RAD);return`[translate ${f(x)} ${f(y)} ${f(zu(y)-D)} [cylinder 0.6 ${f(D+.3)}]]`}
fs.writeFileSync(process.argv[2],`;; Chuk spring, one per claw, low or high by the measured room. 17-7PH strip 0.75, cold rolled (condition C), cut, arched, then aged to CH900. DRAWING, do not make, not tested.
;; Free shape. Underside stands ${H} over the claw at the middle. Dimples ${D} deep, pressed from above, stand in the claw's relief.
[let arch [extrude 8 0 0 [sketch 22 0 0 0 1 0 0 0 1 #[[polygon #[${poly(prof)}]]]]]]
[let ring [difference [translate 0 0 -2 [cylinder ${R0} 6]] [translate 0 0 -1 [cylinder ${R1} 4]]]]
[let end-a [rotate 0 0 ${HALF} [translate 0 0 -2 [cube 40 10 6]]]]
[let end-b [rotate 0 0 ${-HALF} [translate 0 -10 -2 [cube 40 10 6]]]]
;; Keep this order, others exported open or bent.
[let leaf [pipe arch [difference end-a] [difference end-b] [intersection ring]]]
[union [union leaf ${dim(1)}] ${dim(-1)}]
`)
console.log('dimple middle at y',f(26.5*Math.sin(DA*RAD)),'relief ends at y',f(26.5*Math.sin(16*RAD)),'underside there',f(zu(26.5*Math.sin(DA*RAD))),'dimple bottom',f(zu(26.5*Math.sin(DA*RAD))-D))
