# sources (all read 2026-12-16 unless marked)

## repo
- frog: rose-frog `claude/frog-quad` @bfa4723 — frog/FROG.md, frog/out/sizing.json (sizing.py crashes on import today; json used), frog/BOM.csv
- rose: rose `main` @22962da — sizing/family.py (batt_kwh 0.30/0.60, mass 18.0/55.5 kg), head/SPEC.md (3S1P ~50 Wh)
- kywy: rose-kywy `claude/kywy` @2a4cbeb — kywy/README.md, kywy/model.py (2S 2×18650 envelope)
- nerv: rose `claude/nerv-review` @7fca226 — electronics/limb-controller/review/decisions.md, DESIGN.md (XT60 input)

## pages
- LX-225: https://www.hiwonder.com/products/lx-225 (HTTP 429; search snippet "Working voltage 6-8.4V", stall 4 A) [unverified]; https://www.robotshop.com/products/hiwonder-hiwonder-lx-225-serial-bus-servo-25kg-high-torque-data-feedback ($21.99, 25 kg·cm at 7.4 V)
- RobStride manuals (RS02/03/04/06: rated 48 V, 24–60 V (RS06 15–60 V), peak phase 23/43/90/57 A): https://github.com/RobStride/Product_Information , Product Literature/CAN2.0/<model>/
- 49 CFR 173.185 (CFR 2024 edition; live eCFR blocked): https://www.govinfo.gov/content/pkg/CFR-2024-title49-vol2/xml/CFR-2024-title49-vol2-sec173-185.xml — (a)(3) test summary, (c)(1)(iv) 300 Wh highway/rail, (f) damaged
- IATA lithium battery guidance, 2026 regs: https://www.iata.org/contentassets/05e6d8742b0047259bf3a700bc9d42b9/lithium-battery-guidance-document.pdf
- USPS Pub 52 PI 9D: https://pe.usps.com/text/pub52/pub52apxc_032.htm
- UPS hazmat guide (snippets only; page blocked): https://www.ups.com/us/en/support/shipping-support/shipping-special-care-regulated-items/hazardous-materials-guide
- JK BMS: https://shop.jkbms.com/ ; Daly: https://bmsdaly.com/ ; Orion Jr: https://www.orionbms.com/products/orion-bms-jr/ ; ENNOID: https://www.ennoid.me/bms/gen-1 ; REC: https://www.rec-bms.com/
- TI BQ34Z100-G1: https://www.ti.com/product/BQ34Z100-G1 ; BQ40Z80 (2S–6S): https://www.ti.com/product/BQ40Z80/part-details/BQ40Z80RSMR
- Molicel P45B: https://www.batteryspace.com/Molicel-21700-Lithium-Rechargeable-Cell-3.6V-4500mAh-INR-21700-P45B.aspx ; price tiers https://www.batteriesinaflash.com/regular-rechargeable-batteries/molicel-inr-21700-p45b-3-6-volt-4500mah-45a-lithium-ion-cell ($15.95 / $14.00 @120)

## blocked (no figure taken from them)
18650batterystore, imrbatteries, liionwholesale, nkon, ebikes.ca (Grin), digikey, mouser, meanwell, amass, getfpv, FedEx, PHMSA. Chargers, connectors, P50B and pack cases are therefore [unverified].

## rev B (read 2026-12-16)
- Amass AS150U board-mount series (AS150UPB-M) product sheet: https://atta.szlcsc.com/upload/public/pdf/source/20231221/3DF6717C7350B86BDEC169B93D03222B.pdf (DC 500 V; power pins 80 A rated, 100 A for 1 min, 0.20 mΩ; signal pins 3 A; read 2026-12-22. No figure for pulses under 1 min, and the cable-mount parts are not covered)
- Amass AS150U-F (cable half, pack side) product sheet: https://atta.szlcsc.com/upload/public/pdf/source/20220706/9099BAC3F8F6B9A2C79768E315F09F94.pdf (70 A on 8 AWG, 140 A for 1 min; its wiring table says 80 A for 8 AWG)
- Molicel P50B TDS V1.1: https://www.fsaeonline.com/content/Molicel-TDS--INR-21700-P50B-80122.pdf (5.0 Ah, 60 A, charge 5 A std / 25 A max, −20–60 °C charge, DCIR 12.8 mΩ, 71 g)
- Molicel P45B: https://www.18650batterystore.com/products/molicel-p45b ($7.99, sold out; 0–60 °C charge, 9 A max charge)
- P50B stock: https://www.batteryspace.com/Molicel-21700-Lithium-Rechargeable-Cell-3.6V-5000mAh-INR-21700-P50B.aspx (in stock, no single cells)
- Daly CAN protocol: https://jblance.github.io/powermon/protocol_docs/daly_can/ (250 kbit/s, IDs 0x90–0x98)
- JK esphome (UART/BLE, no CAN): https://github.com/syssi/esphome-jk-bms
- TI LM5050-1 (5–75 V): https://www.ti.com/product/LM5050-1
- UN38.3 cost/lead time: https://blog.epectec.com/why-dot-un-38.3-is-required-for-lithium-batteries (2021: ~16 packs, 4–6 weeks, $5–7k)
- still not read: connectors, fuses, chargers, welders, Ohio fire code, LM74800/LTC4359 pages.

## rev C (2026-12-16)
- Daly K-series smart BMS (3–24S, 40/60/100 A, CAN, RS485, dual UART) [page, built-in browser]: https://www.dalybms.com/48v-lifepo4-bms-daly-k-series-smart-bms-3s-to-24s-40a-60a-100a-product/ — no dimensions or standby current in the page text
- Grin Cycle Satiator standard 8 A USD $335; HV 5 A $340 (out of stock) [page]: https://ebikes.ca/catalogsearch/result/?q=satiator
- search-result pages (not opened; treat as unverified until the datasheet is read):
  - AS150U 70–75 A cont / 140 A peak / 500 V DC, 4 signal contacts: https://www.rotorama.com/product/amass-as150u-1-par , https://www.jameco.com/z/AS150U-F-Amass-DC-Supply-Female-Plug-AS150U-70A-500V-Copper-Gold-Flash-Straight-Cable-Mount-with-Leads-6AWG-Yellow_2844567.html , Amass sheet https://atta.szlcsc.com/upload/public/pdf/source/20231221/3DF6717C7350B86BDEC169B93D03222B.pdf
  - Littelfuse BF1 58V (30–200 A, 1 kA @ 58 V dc): https://www.littelfuse.com/products/fuses/automotive-passenger-car/high-current-fuses/bf1-58v ; OptiFuse MIDA-100A 58 VDC / 1000 A DC: https://www.jameco.com/z/MIDA-100A-OptiFuse-Circuit-Protection-Fuse-MIDI-Style-Bolt-On-58V-100A_2709111.html
  - 2025 Ohio Fire Code (IFC 2021 base, Ch. 12 from IFC 2024), new permit 105.5.53 for Li-ion storage: https://dam.assets.ohio.gov/image/upload/com.ohio.gov/SFM/Code/2025_Significant_Changes_CSI.pdf , https://dam.assets.ohio.gov/image/upload/com.ohio.gov/SFM/Code/IBR_Draft_-_2025_OFC_-_JCARR.pdf
- still not read: generic UL-listed 50.4 V 5 A charger price, Mean Well NPB price, welders/test gear, Daly dimensions + standby current.

## rev D (2026-12-19)
- Littelfuse BF1 58V datasheet (rev 05/2026; 150 A and 200 A short-circuit only; 40–150 A 2000 A @ 58 V dc; time-current and derating tables): https://www.littelfuse.com/assetdocs/littelfuse-datasheet-142-bf1-58v?assetguid=837e42d2-ca5a-4d2e-8438-0342b74c753a ; product page (30–200 A, UL Recognized, 1 kA @ 58 V dc): https://www.littelfuse.com/products/fuses/automotive-passenger-car/high-current-fuses/bf1-58v [page]
- OptiFuse MIDA datasheet rev N (1000 A @ 58 VDC, 2.0–3.0 Nm, opening times): https://www.optifuse.com/optifuse_ecommerce_tools/datasheets/MIDA.pdf ; Jameco MIDA-100A ($3.21 at 10+, agency approvals N/A, 1.65 × 0.47 × 0.31 in): https://www.jameco.com/z/MIDA-100A-OptiFuse-Circuit-Protection-Fuse-MIDI-Style-Bolt-On-58V-100A_2709111.html [page]
- TI BQ34Z100-G1 product page (I²C + HDQ, 32 A standard config, sleep currents; BQ34Z100-R2 newer): https://www.ti.com/product/BQ34Z100-G1 [page]
- ADI MAX17205 (ModelGauge m5 EZ, 2S/3S, I²C, from $2.79 at 1k): https://www.analog.com/en/products/max17205.html [page]
- not read: BQ34Z100-G1 datasheet body (sense range, voltage divider for 2S, chemistry table), MAX17205 datasheet (sense range), BF1 outline drawing.
