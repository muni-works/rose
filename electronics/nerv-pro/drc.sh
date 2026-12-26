#!/bin/bash
# nerv pro: KiCad 10.0.9's DRC of the board with our own rules, areas refilled, on scratch copies. Same as nerv/drc.sh.
# First it proves the rules count: the high-voltage class is set to 5 mm, and KiCad has to complain about it.
# Then what KiCad doesn't look at, on the filled board: the parts' own metal against foreign copper, the number of vias side by side
# on every high-current path, and pads of power nets that only a thin track connects.
#   drc.sh nerv-pro.kicad_pcb OUT
set -euo pipefail
cd "$(dirname "$0")"
pcb=$1; out=$2; mkdir -p "$out/real" "$out/proof"
for d in real proof; do
  # classes in the board file would win over the project's
  sed '/^\t(net_class/,/^\t)/d' "$pcb" > "$out/$d/nerv-pro.kicad_pcb"
  cp nerv-pro.kicad_pro nerv-pro.kicad_dru "$out/$d/"
done
rm "$out/proof/nerv-pro.kicad_dru"
node -e 'const f=process.argv[1],fs=require("fs"),p=JSON.parse(fs.readFileSync(f));p.net_settings.classes.find(c=>c.name==="HV").clearance=5;fs.writeFileSync(f,JSON.stringify(p))' "$out/proof/nerv-pro.kicad_pro"
drc() { docker run --rm --memory 5g --cpus 2 -u "$(id -u)" -e HOME=/tmp -v "$out/$1:/w" kicad/kicad:10.0.9 \
  kicad-cli pcb drc --refill-zones --save-board --severity-all --all-track-errors --format json -o /w/drc.json /w/nerv-pro.kicad_pcb > "$out/$1/log.txt" 2>&1; }
drc real & a=$!; drc proof & b=$!; wait $a; wait $b
node -e '
const fs=require("fs"),read=d=>JSON.parse(fs.readFileSync(process.argv[1]+"/"+d+"/drc.json"))
const count=v=>v.reduce((o,x)=>(o[x.severity+" "+x.type]=(o[x.severity+" "+x.type]??0)+1,o),{})
const proof=count(read("proof").violations),real=read("real")
console.log("proof, HV at 5 mm:",proof["error clearance"]??0,"clearance errors")
if((proof["error clearance"]??0)<50){console.log("FAILED: the rules do not count");process.exit(1)}
console.log("real:",count(real.violations),"unconnected:",real.unconnected_items.length)
const errors=real.violations.filter(v=>v.severity==="error").length+real.unconnected_items.length
process.exit(errors?1:0)' "$out"
node ../../shared/metal-check/metal.ts "$out/real/nerv-pro.kicad_pcb" nerv-pro.metal.json --parts nerv-pro.parts.json --volts nerv-pro.volts.json --filled
node ../../shared/via-check/vias.ts "$out/real/nerv-pro.kicad_pcb" nerv-pro.current.json
node ../../shared/thin-check/thin.ts "$out/real/nerv-pro.kicad_pcb" nerv-pro.thin.json
