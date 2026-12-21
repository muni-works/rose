"""LPDDR5 for kore v0: 2x Micron MT62F2G32D4DS (8 GB x32 dual-channel, 315-ball) = 16 GB x64.

Topology, rails and wiring after ROCK 5B+ v1.2 sheet 14 "LPDDR5_315P_2X32bit" [5B+]:
  SoC CH0 sub A/B -> U_DRAM0 channel A/B, CH1 sub C/D -> U_DRAM1 channel A/B, bits 1:1 by name
  (5B+ swaps nothing; LPDDR5 swizzle rules not confirmed, so none here).
  VDD1 1.8 V = VCC_1V8_S3 (RK806 BUCK10); VDD2H 1.05 V = VDD2_DDR_S3 (BUCK6);
  VDD2L 0.9 V = own SY8089 buck; VDDQ 0.5 V = VDDQ_DDR_S0 (BUCK9);
  SoC DDR_CHx_VDDQ_CKE = VDD2H through a 120R bead [5B+].
  ZQ 240R 1% to VDDQ on every SoC ZQ ball and each DRAM; one DDR_RESET to all.
"""
import csv, os, re


def build(g):
    soc, part, r, c, decouple, fb, emit, FP, SOC = (g[k] for k in ('soc', 'part', 'r', 'c', 'decouple', 'fb', 'emit', 'FP', 'SOC'))
    soc_net = g['soc_net']
    here = g['HERE']
    emit(';; ---- LPDDR5 16 GB: 2x MT62F2G32D4DS x32, SoC CH0 -> U_DRAM0, CH1 -> U_DRAM1 [5B+]')
    # rails
    emit(';; VDD2H / VDDQ setpoints: RK806 BUCK6 1.05 V and BUCK9 0.5 V (FB dividers, ref 0.5 V [E from brain ratios])')
    r('110k', 'VDD2_DDR_S3', 'PMIC_FB6', FP['R0402'])    # brain: 120k/100k -> 1.1 V => Vref 0.5 V; 110k/100k -> 1.05 V [E]
    r('100k', 'PMIC_FB6', 'GND')
    c('100p', 'VDD2_DDR_S3', 'PMIC_FB6')
    r('0', 'VDDQ_DDR_S0', 'PMIC_FB9')                    # 0.5 V = Vref: FB tied to the output [E]
    r('100k', 'PMIC_FB9', 'GND')
    r('100R', 'VDD_DDR_S0', 'GND')
    fb('VDD2_DDR_S3', 'VDDQ_DDR_CKE_S3')                 # [5B+] FB3802
    decouple('VDDQ_DDR_CKE_S3', '1u', '2x100n')
    emit(';; VDD2L 0.9 V: SY8089 from VCC_SYSIN, 100k/200k on a 0.6 V FB [5B+]')
    part(g['ref']('U'), 'kore:SY8089', 'SY8089AAC', 'Package_TO_SOT_SMD:SOT-23-5',
         [('4', 'VCC_SYSIN'), ('2', 'GND'), ('1', 'VDD2L_EN'), ('3', 'VDD2L_LX'), ('5', 'VDD2L_FB')])
    r('10k', 'VCC_1V8_S3', 'VDD2L_EN')                    # on with the S3 domain [E]
    c('10u', 'VCC_SYSIN')
    g['l']('2.2u', 'VDD2L_LX', 'VDD2L_DDR_S3', 'Inductor_SMD:L_1008_2520Metric')
    r('100k', 'VDD2L_DDR_S3', 'VDD2L_FB')
    r('200k', 'VDD2L_FB', 'GND')
    c('100p', 'VDD2L_DDR_S3', 'VDD2L_FB')
    decouple('VDD2L_DDR_S3', '2x22u')

    dram_tbl = [(x['ball'], x['name']) for x in csv.DictReader(open(os.path.join(here, 'lib/lpddr5_pins.csv')))]
    assert len(dram_tbl) == 315
    for b, n in SOC:   # SoC CKE-domain and reset/ZQ
        if re.match(r'^DDR_CH\d_VDDQ_CKE$', n):
            soc_net[b] = 'VDDQ_DDR_CKE_S3'
            g['soc_why'][b] = 'power'
    for ch, subs in ((0, ('A', 'B')), (1, ('C', 'D'))):
        dram = {}
        for b, n in dram_tbl:
            rail = {'VDD1': 'VCC_1V8_S3', 'VDD2H': 'VDD2_DDR_S3', 'VDD2L': 'VDD2L_DDR_S3', 'VDDQ': 'VDDQ_DDR_S0',
                    'VSS': 'GND'}.get(n)
            if rail:
                dram[b] = rail
                continue
            if n in ('NC', 'RFU'):
                continue
            if n.startswith('ZQ'):
                dram[b] = f'DRAM{ch}_ZQ'
                continue
            if n == 'RESET_n':
                dram[b] = 'DDR_RESET'
                continue
            m = re.match(r'^(DQ\d+|DMI\d|CA\d|CK_[tc]|CS[01]|WCK\d_[tc]|RDQS\d_[tc])_([AB])$', n)
            assert m, n
            sig, side = m.groups()
            sub = subs[0] if side == 'A' else subs[1]
            socname = sig
            socname = re.sub(r'^CA', 'A', socname)
            socname = re.sub(r'^DMI', 'DM', socname)
            socname = {'CK_t': 'CK', 'CK_c': 'CKB', 'CS0': 'LP4/4X_CKE0/LP5_CS0', 'CS1': 'LP4/4X_CKE1/LP5_CS1'}.get(socname, socname)
            socname = re.sub(r'^WCK(\d)_t$', r'WCK\1P', re.sub(r'^WCK(\d)_c$', r'WCK\1N', socname))
            socname = re.sub(r'^RDQS(\d)_t$', r'DQS\1P', re.sub(r'^RDQS(\d)_c$', r'DQS\1N', socname))
            net = f'D{ch}{sub}_{sig}'
            soc(f'DDR_CH{ch}_{socname}_{sub}', net)
            dram[b] = net
        part(f'U_DRAM{ch}', 'kore:LPDDR5', 'MT62F2G32D4DS-020 WT:D (8 GB LPDDR5 x32)', 'kore:Micron_TFBGA-315_12.4x15mm',
             sorted(dram.items()))
        r('240R 1%', f'DRAM{ch}_ZQ', 'VDDQ_DDR_S0', FP['R0201'])
        decouple('VCC_1V8_S3', '1u', '2x100n')
        decouple('VDD2_DDR_S3', '2x10u', '2x1u', '8x100n')
        decouple('VDD2L_DDR_S3', '1u', '4x100n')
        decouple('VDDQ_DDR_S0', '2x1u', '6x100n')
        for sub in subs:
            soc(f'DDR_CH{ch}_ZQ_{sub}', f'SOC_ZQ_{ch}{sub}')
            r('240R 1%', f'SOC_ZQ_{ch}{sub}', 'VDDQ_DDR_S0', FP['R0201'])
            soc(f'DDR_CH{ch}_RESET_{sub}', 'DDR_RESET')
    c('1n 25V', 'DDR_RESET')
