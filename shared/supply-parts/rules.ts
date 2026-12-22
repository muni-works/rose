// What each chip needs on its supply pins, one entry per chip whose sheet has been read. Sizes in µF, µH and ohms.
// Add a chip only from the maker's own sheet, and say where in it. `real` means the sheet asks for that much at the working voltage.

type Cap = { kind: "cap"; pin: RegExp; to?: RegExp; min?: number; max?: number; real?: true; /** one capacitor of this size, not the net's total */ each?: true };
type Coil = { kind: "coil"; pin: RegExp; min: number; max: number; part?: RegExp; partWhy?: string };
type Series = { kind: "series"; pin: RegExp; min: number; max: number };
export type Need = Cap | Coil | Series;
/** `person`: what the sheet asks for that this check can't decide. It keeps the chip at "partly" until someone reads it. */
export type Rule = { chip: RegExp; sheet: string; needs: Need[]; person?: string[] };

const cap = (pin: RegExp, min: number, more: Partial<Cap> = {}): Cap => ({ kind: "cap", pin, min, ...more });
const real = true as const;
const each = true as const;

/** A shared rail always has enough in total. Whether one sits at each pin shows only in the placement. */
const NEAR = "a 0.1 uF capacitor close to each supply pin: look at the placement";

export const RULES: Rule[] = [
  {
    chip: /^RP2350/,
    sheet: "RP2350 datasheet 6.3.8, figure 25",
    needs: [
      { kind: "series", pin: /^VREG_AVDD$/, min: 30, max: 36 },
      cap(/^VREG_AVDD$/, 4.7),
      cap(/^VREG_VIN$/, 4.7, { real, each }),
      // Two of 4.7 on the 1.1 V net: at the regulator and at the far DVDD pin.
      cap(/^VREG_FB$/, 9, { max: 12 }),
      { kind: "coil", pin: /^VREG_LX$/, min: 2.6, max: 4, part: /AOTA-B201610S3R3/, partWhy: "the coil has to be marked for polarity (AOTA-B201610S3R3-101-T)" },
    ],
  },
  {
    chip: /^TPS629210/,
    sheet: "TI SLVSGE0B tables 9-3 and 9-4",
    // 47 µF at 2.2 µH is the largest entry without extra ESR, counted to +20 %.
    needs: [{ kind: "coil", pin: /^SW$/, min: 1.5, max: 4.7 }, cap(/^VOS$/, 10, { max: 56 })],
  },
  {
    chip: /^TLV62569/,
    sheet: "TI TLV62569 table 4 and its input capacitor section",
    needs: [{ kind: "coil", pin: /^SW$/, min: 1, max: 2.2 }, cap(/^VIN$/, 4.7)],
    person: ["output capacitor: the output isn't on a pin, so compare it with table 4 by hand"],
  },
  {
    chip: /^LM5164/,
    sheet: "TI LM5164 pin table and 8.2.2",
    needs: [cap(/^BST$/, 0.0022, { to: /^SW$/, max: 0.0022 }), cap(/^VIN$/, 2.2)],
    person: ["input: TI's own circuit has two of 2.2 uF; output capacitor, ripple network and input damping by hand"],
  },
  { chip: /^LM5145/, sheet: "TI LM5145, VCC section", needs: [cap(/^VCC$/, 1, { max: 5 }), cap(/^BST$/, 0.1, { to: /^SW$/ })], person: ["input and output capacitors, coil and compensation by hand"] },
  { chip: /^AP2112/, sheet: "Diodes AP2112, application circuit and note 4: 1 uF X5R or X7R in and out", needs: [cap(/^VIN$/, 1), cap(/^VOUT$/, 1)] },
  { chip: /^TPD4E05U06/, sheet: "TI TPD4E05U06 pin table: no supply pin", needs: [] },
  { chip: /^TPS709/, sheet: "TI TPS709 8.1.1: 1.5 uF real from 1.5 V up", needs: [cap(/^OUT$/, 1.5, { real, max: 47 })] },
  { chip: /^LM74700/, sheet: "TI LM74700 recommended operating conditions", needs: [cap(/^VCAP$/, 0.1, { to: /^ANODE$/, real })] },
  {
    chip: /^TPS4811/,
    sheet: "TI TPS4811 pin table and equation 20",
    needs: [cap(/^BST$/, 0.1, { to: /^SRC$/, real })],
    person: ["BST capacitor in uF has to be at least the total gate charge of its FETs in uC, at the working voltage"],
  },
  { chip: /^TPS56C215/, sheet: "TI TPS56C215, VREG5 and equation 9", needs: [cap(/^VREG5$/, 4.7)], person: ["input capacitors (equation 9), coil and output capacitors by hand"] },
  {
    chip: /^DP83TC812/,
    sheet: "TI SNLS654D table 6-1",
    needs: [cap(/^VDDA$/, 0.47, { each }), cap(/^VDDMAC$/, 0.47, { each }), cap(/^VSLEEP$/, 0.1, { each }), cap(/^(CAP21|PIN_21)$/, 2.2, { each })],
    person: ["ferrite bead in front of VDDIO and VDDMAC"],
  },
  { chip: /^USB2514B/, sheet: "Microchip DS00001692: at most 0.1 uF", needs: [cap(/^CRFILT$/, 0, { max: 0.1 }), cap(/^PLLFILT$/, 0, { max: 0.1 })], person: [NEAR] },
  {
    chip: /^LAN7801/,
    sheet: "Microchip DS00002123J figure 4-1",
    needs: [cap(/^REF_FILT$/, 1), cap(/^VDD25_REG_OUT$/, 1), { kind: "coil", pin: /^VDD12_SW_OUT$/, min: 3.3, max: 3.3 }, cap(/^VDD12_SW_FB$/, 10, { each })],
    person: [NEAR],
  },
  {
    chip: /^BQ25713/,
    sheet: "TI SLUSD83C pin table",
    needs: [cap(/^REGN$/, 2.2), cap(/^VDDA$/, 1), { kind: "series", pin: /^VDDA$/, min: 10, max: 10 }, cap(/^BTST1$/, 0.047, { to: /^SW1$/ }), cap(/^BTST2$/, 0.047, { to: /^SW2$/ }), cap(/^SRP$/, 0.1, { to: /^SRN$/ })],
    person: ["input, system and battery capacitors and the coil by hand"],
  },
  { chip: /^TPS25751/, sheet: "TI TPS25751 recommended capacitance", needs: [cap(/^VIN_3V3$/, 5, { real }), cap(/^LDO_3V3$/, 5, { real, max: 25 }), cap(/^LDO_1V5$/, 4.5, { real, max: 12 }), cap(/^VBUS$/, 1, { real, max: 10 })] },
  { chip: /^BQ769(42|52)/, sheet: "TI BQ76952 recommended conditions: CREG18, C(CP1)", needs: [cap(/^REG18$/, 1.8, { real, max: 22 }), cap(/^CP1$/, 0.1, { to: /^BAT$/, real, max: 2.2 })], person: ["REGIN, REG1, BAT and cell filters by hand"] },
  { chip: /^MCP1703A/, sheet: "Microchip MCP1703A 5.1 and output capacitor section", needs: [cap(/^VO$/, 1, { real, max: 22 })] },
  { chip: /^TPS7A4001/, sheet: "TI TPS7A4001 features: over temperature and tolerance", needs: [cap(/^IN$/, 1, { real }), cap(/^OUT$/, 4.7, { real })] },
  { chip: /^TLV757/, sheet: "TI TLV757P pin table", needs: [cap(/^IN$/, 1), cap(/^OUT$/, 1)] },
  { chip: /^TPS255[23]/, sheet: "TI SLVS841G table 5-1", needs: [cap(/^IN$/, 0.1)], person: [NEAR] },
  { chip: /^TPS2660[012]/, sheet: "TI SLVSDG2G, section 7.3", needs: [cap(/^IN$/, 0.1), cap(/^OUT$/, 0.1)], person: [NEAR] },
  { chip: /^TPS7A91/, sheet: "TI SBVS282A table 4-1", needs: [cap(/^IN$/, 10), cap(/^OUT$/, 10)] },
  { chip: /^INA228/, sheet: "TI INA228, supply filter", needs: [cap(/^VS$/, 0.1)], person: [NEAR] },
  { chip: /^TMP102/, sheet: "TI TMP102, first page", needs: [cap(/^V\+$|^VCC$|^VDD$/, 0.01)], person: ["a 0.01 uF capacitor close to its supply pin: look at the placement"] },
  { chip: /^(MCP2562FD|TCAN104[24])/, sheet: "Microchip and TI: 0.1 uF at each supply pin", needs: [cap(/^(VDD|VCC)$/, 0.1), cap(/^VIO$/, 0.1)], person: [NEAR] },
  { chip: /^MCP2518FD/, sheet: "Microchip MCP2518FD, application circuit", needs: [cap(/^VDD$/, 0.1)], person: [NEAR] },
  { chip: /^ISOW1044/, sheet: "TI ISOW1044, application figure", needs: [cap(/^VDD$/, 10), cap(/^VISOOUT$/, 10)], person: ["ISOW1044's second ground has to be the low side of its output capacitors"] },
];
