// The arm half on the chest, under the neck: the EL05 one without its raised pad and without the motor's three pin holes. node chest.mjs arm-el05-lathe.loon arm-chest-lathe.loon
import fs from 'fs'
let s=fs.readFileSync(process.argv[2],'utf8');const r=(a,b)=>{if(s.split(a).length!==2)throw Error('not found once: '+a);s=s.replace(a,()=>b)}
const i=s.indexOf(';; raised pad:'),j=s.indexOf('[let spigotp ');if(i<0||j<i)throw Error('pad');s=s.slice(0,i)+s.slice(j)
r('  [union pad]\n','');r('  [difference pins]\n','');s=s.replace(/^\[let pins .*\n/m,'')
r(';; chuk, arm half for EL05, lathe version.',';; chuk, arm half for the chest (under the neck), lathe version. Written by chest.mjs from arm-el05-lathe.loon: no raised pad, no pin holes. Stands with its whole face on a flat plate, six M4 on a 24 circle.')
if(/\bpad\b(?!,)|pins/.test(s.split('\n').slice(1).join('\n')))throw Error('left over')
fs.writeFileSync(process.argv[3],s)
