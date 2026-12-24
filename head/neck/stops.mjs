// Outline of the two nod stops on the tray's left upright, used by tray.mjs. Neck frame: x forward, y left, z up from the foot's edge.
// Nod: the left arm, 20 wide there, meets a stop at 20 down and at 19 back. Everything stays over z 70, so the head hides it.
const R=Math.PI/180,HALF=10,A=20.75,RI=20,RO=29.5
export const FACE=55 // tray's ring is open between these two angles, from straight up
// drawn for an arm tipped 19.5, in a frame with the motor's axis at (0,0). Angles from straight up, the face lies 10 off the arm's middle
const MID=19.5,rot=(p,a)=>[p[0]*Math.cos(a)+p[1]*Math.sin(a),-p[0]*Math.sin(a)+p[1]*Math.cos(a)] // clockwise by a
const face=u=>rot([HALF,u],MID*R)
const arc=(r,a,b)=>{const n=Math.ceil(Math.abs(b-a)/3);return Array.from({length:n+1},(_,i)=>{const t=(a+(b-a)*i/n)*R;return[r*Math.sin(t),r*Math.cos(t)]})}
const ang=p=>Math.atan2(p[0],p[1])/R,u0=Math.sqrt(RI*RI-HALF*HALF),u1=Math.sqrt(RO*RO-HALF*HALF)
export const out=[face(u0),...arc(RO,ang(face(u1)),62),...arc(28.2,72,78),[24,1],[23.5,-3.6],[18.2,-3.6],...arc(17,96,72),...arc(RI,66,ang(face(u0))+1.5)]
// turned about the motor's screw until the face stands at the wanted angle
export const stop=s=>{const d=((s>0?20:19)-MID)*R,g=([x,z])=>{const q=rot([x-A,z],d);return[s*(q[0]+A),q[1]]};return g}
