// Shows KiCad's rule check report. Stops with an error if anything but the missing library name is in it. node drc.mjs drc.json
import fs from 'fs'
const r=JSON.parse(fs.readFileSync(process.argv[2])),bad=r.violations.filter(v=>v.type!=='lib_footprint_issues')
for(const v of bad.slice(0,20))console.log(v.severity,v.type,v.description,'|',v.items.map(i=>i.description).join(' // '))
console.log(`rule check: ${bad.length} errors or warnings, ${r.unconnected_items.length} not connected`);if(bad.length||r.unconnected_items.length)process.exit(1)
