// Writes gryp-chuk-plate-sizes.svg: section through lug, claw and spring, with the sizes the shop has to hold. Not to scale across the spring.
import fs from 'fs'
const S=34,X=r=>90+(r-20)*S,Y=z=>150+z*S,o=[],T=(x,y,t,a='start',c='#111',w=400)=>o.push(`<text x="${x}" y="${y}" text-anchor="${a}" fill="${c}" font-weight="${w}">${t}</text>`)
const P=(p,f,s='#111')=>o.push(`<polygon points="${p.map(([r,z])=>X(r)+','+Y(z)).join(' ')}" fill="${f}" stroke="${s}"/>`)
P([[20,-2.4],[31,-2.4],[31,6],[24.6,6],[24.6,3.6],[28.4,3.6],[28.4,0],[20,0]],'#c9ccd1')          // arm half
P([[24.9,3.6-.75],[28.1,3.6-.75],[28.1,3.6],[24.9,3.6]],'#e8a33d')                                  // spring, flat
P([[20,0],[24,0],[24,.2],[28.1,.2],[28.1,2.55],[24,2.55],[24,7],[20,7]],'#7fb0e6')                   // plate
P([[20,7],[28.5,7],[28.5,10.175],[20,10.175]],'#e4e6e9')                                            // top disc
const dim=(r,z0,z1,t,from)=>{const x=X(r);o.push(`<path d="M${x-6} ${Y(z0)}H${x+6}M${x-6} ${Y(z1)}H${x+6}M${x} ${Y(z0)}V${Y(z1)}" stroke="#b00" fill="none"/>`);for(const z of[z0,z1])o.push(`<path d="M${X(from)} ${Y(z)}H${x}" stroke="#b00" stroke-width=".6" stroke-dasharray="3 3" fill="none"/>`);T(x+10,(Y(z0)+Y(z1))/2+5,t,'start','#b00',600)}
dim(32,0,3.6,'C 3.60 ± 0.05',28.4);dim(37,0,6,'D 6.0 ± 0.1',31);dim(41.5,0,7,'B 7.0 ± 0.1',28.5);dim(46,0,2.55,'A 2.55 ± 0.05',28.1);dim(50.8,.2,2.55,'E lug 2.35 + 0 / − 0.1',28.1)
T(X(20.3),Y(-1),'chuk arm half (on the arm)');T(X(20.2),Y(4.2),'tool plate');T(X(25.05),Y(1.5),'lug');T(X(25),Y(3.35),'F spring, flat');T(X(25),Y(5),'claw');T(X(20.3),Y(8.7),"gryp's top disc");T(X(20.3),Y(.35)-18,'')
T(90,40,'gryp chuk plate, locked in the arm half: sizes to hold, mm','start','#111',700);T(90,62,'All from the rest face (where plate and arm half touch). Section at a claw, axis of the arm to the left.')
fs.writeFileSync('gryp-chuk-plate-sizes.svg',`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1330 530" font-family="sans-serif" font-size="15"><rect width="1330" height="530" fill="#fff"/>${o.join('\n')}</svg>\n`)
