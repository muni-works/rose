"""Keep only the placements fitted in one stuffing: cpl_filter.py cpl_all.csv bom_raw.csv out.csv
(bom_raw is KiCad's grouped BOM export for that stuffing; rows with DNP set are left out)."""
import csv, sys
fit = set()
for r in csv.DictReader(open(sys.argv[2])):
    if not r.get('DNP', '').strip():
        fit |= {x.strip() for x in r['Refs'].split(',')}
rows = list(csv.reader(open(sys.argv[1])))
w = csv.writer(open(sys.argv[3], 'w')); w.writerow(rows[0]); n = 0
for r in rows[1:]:
    if r[0] in fit:
        w.writerow(r); n += 1
print(n, 'placements')
