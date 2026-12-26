// writes neck.loon: the mini's printed neck cover, unchanged inside, with the full robot's wider neck round it, in one piece
// usage: node neck.mjs > neck.loon
import fs from 'fs'
const src = fs.readFileSync(new URL('../../../mini/head/neck/neck-shell.loon', import.meta.url), 'utf8')
const f = v => +v.toFixed(3), N = 180, WALL = 2.2, TOP = 51
// agreed outside: z over the foot, radius
const OUT = [[0, 60.59], [3, 59.15], [6, 57.68], [9, 56.12], [12, 54.6], [15, 53.24], [18, 52], [21, 50.85], [24, 49.8], [27, 48.86], [30, 48.07], [33, 47.41], [36, 46.88], [39, 46.51], [42, 46.1], [45, 45.5], [48, 44.6], [51, 43.38]]
// the cover's own outside, for the inner edge of the ribs
const COVER = [[3, 36.8], [6, 35.2], [9, 33.2], [12, 31.2], [15, 29.9], [18, 28.6], [21, 27.7], [24, 27.1], [27, 26.7], [30, 26.6], [36, 26.5], [39, 26.5]]
const at = (t, z) => { const i = Math.max(1, t.findIndex(p => p[0] >= z)), [a, b] = [t[i - 1], t[i]]; return a[1] + (b[1] - a[1]) * (z - a[0]) / (b[0] - a[0]) }
const ring = (z, r) => ` #[${f(z)} #[${Array.from({ length: N }, (_, i) => `${f(r * Math.cos(2 * Math.PI * i / N))} ${f(r * Math.sin(2 * Math.PI * i / N))}`).join(' ')}]]`
const inner = [[-1, at(OUT, 0) - WALL + 0.4], ...OUT.map(([z, r]) => [z, r - WALL]), [TOP + 1, 43.38 - WALL - 0.3]]
const rib = [...COVER.map(([z, r]) => [r - 0.6, z]), ...COVER.map(([z]) => [at(OUT, z) - 1.1, z]).reverse()]
const angles = [30, 90, 150, 210, 270, 330]
console.log(src.replace(/^;;.*\n/, `;; Full robot's neck: the mini's cover and the wide outside round it, one printed piece (PETG or ASA, 0.4 nozzle, standing on its foot). DRAWING, do not make.\n;; Written by neck.mjs from mini/head/neck/neck-shell.loon, whose inside, screws and seats stay as they are. z 0 is the foot, 1 over the body's collar.\n`)
  .replace(/\[root shell "print"\]\s*$/, `; ---- the full robot's outside
[let wide-out [loft [map sk #[\n${OUT.map(p => ring(...p)).join('\n')}]]]]
[let wide-in [loft [map sk #[\n${inner.map(p => ring(...p)).join('\n')}]]]]
; closed underneath, 1.6 thick, from the cover's foot to the outside, and six ribs between the two
[let floor-ring [difference [translate 0 0 -1 [cylinder-n 36.7 4 180]] [intersection wide-out [translate -80 -80 0 [cube 160 160 1.6]]]]]
[let rib [fn [a] [rotate 0 0 a [extrude 0 1.6 0 [sketch 0 -0.8 0 1 0 0 0 0 1 #[[polygon #[${rib.map(p => p.map(f).join(' ')).join('  ')}]]]]]]]]
[root [sum #[[difference wide-in wide-out] floor-ring shell${angles.map(a => ` [rib ${a}]`).join('')}]] "print"]`))
