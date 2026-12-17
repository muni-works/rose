"""Priced, grouped BOM per variant from KiCad's BOM export.  bom_price.py raw.csv out.csv
Prices: TI page prices from ../bom.csv (2026-12-16, label page); everything else est by part class (label est).
Nothing here is a quote."""
import csv, re, sys
PAGE = {  # value substring -> (q1, q100) from ../bom.csv
    'LM5145': (3.699, 3.241), 'CSD19537': (1.122, 0.927), 'LM74700': (2.536, 2.094), 'TPS56C215': (3.221, 2.660),
    'TPS629210': (1.465, 1.210), 'TPS25751': (2.980, 2.611), 'BQ25713': (2.874, 2.519), 'BQ77915': (1.967, 1.624),
    'TPS22918': (0.476, 0.324), 'TXS0108': (1.079, 0.830), 'SN74AUP1T34': (0.459, 0.353), 'CSD17578': (0.476, 0.324)}
EST = [  # regex on value / footprint -> (q1, q100)
    (r'MAX98357', (1.80, 1.00)), (r'USB2514', (1.90, 1.30)), (r'AP2112', (0.30, 0.10)), (r'PCA9306', (0.60, 0.30)),
    (r'USBLC6|TPD4E', (0.40, 0.20)), (r'24LC|24AA', (0.90, 0.50)), (r'SODIMM', (4.00, 2.50)), (r'M\.2|M2_M', (1.20, 0.70)),
    (r'FFC|FH12', (0.80, 0.40)), (r'HDMI', (0.90, 0.50)), (r'USB_C|USB-C', (0.60, 0.35)), (r'XT30', (0.60, 0.40)),
    (r'FTSH|Samtec', (3.50, 2.20)), (r'JST|Conn_', (0.30, 0.15)), (r'XAL1010', (2.50, 1.60)), (r'XAL6030|XAL', (1.20, 0.70)),
    (r'L_0805', (0.10, 0.05)), (r'BSS138', (0.05, 0.02)), (r'SW_DPDT|JS202', (0.40, 0.20)), (r'polymer|CP_Elec', (0.60, 0.35)),
    (r'SMBJ|SS510|D_SMB|D_SMC', (0.25, 0.12)), (r'BAT54|SOD-123|zener', (0.05, 0.02)), (r'Fuse|fuse', (0.15, 0.08)),
    (r'Shunt|2512|1206', (0.15, 0.06)), (r'MountingHole', (0.0, 0.0)), (r'C_1210|C_1206', (0.08, 0.03)), (r'.', (0.01, 0.004))]
rows = list(csv.DictReader(open(sys.argv[1])))
out = csv.writer(open(sys.argv[2], 'w')); out.writerow(['Refs', 'Value', 'Footprint', 'Qty', 'q1_each', 'q100_each', 'label'])
t1 = t100 = 0
for r in rows:
    if r.get('DNP', '').strip() or r['Refs'].startswith('PF'):
        continue
    key = r['Value'] + ' ' + r['Footprint']; q = int(r['Qty'])
    hit = next(((v, 'page') for k, v in PAGE.items() if k in key), None) or next(((v, 'est') for k, v in EST if re.search(k, key)), None)
    (p1, p100), lab = hit
    t1 += q * p1; t100 += q * p100
    out.writerow([r['Refs'], r['Value'], r['Footprint'].split(':')[-1], q, p1, p100, lab])
out.writerow(['TOTAL', '', '', '', round(t1, 2), round(t100, 2), 'mixed page/est'])
print('BOM q1 $%.2f  q100 $%.2f' % (t1, t100))
