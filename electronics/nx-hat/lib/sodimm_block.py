"""Print the loon [part "U1" ...] block for the Orin SO-DIMM: module pin name -> hat net.
Pins not listed here are left unconnected (vcad places a no-connect; listed in OPEN.md)."""
import os
NET = {
 'GND': 'GND', 'VDD_IN': '+5V_MOD', 'POWER_EN': 'POWER_EN', 'FORCE_RECOVERY~': 'FORCE_REC',
 # CSI: cam0 on CSI0 (2-lane), cam1 on CSI2 (2-lane)
 'CSI0_D0_N': 'CAM0_D0_N', 'CSI0_D0_P': 'CAM0_D0_P', 'CSI0_D1_N': 'CAM0_D1_N', 'CSI0_D1_P': 'CAM0_D1_P',
 'CSI0_CLK_N': 'CAM0_CK_N', 'CSI0_CLK_P': 'CAM0_CK_P',
 'CSI2_D0_N': 'CAM1_D0_N', 'CSI2_D0_P': 'CAM1_D0_P', 'CSI2_D1_N': 'CAM1_D1_N', 'CSI2_D1_P': 'CAM1_D1_P',
 'CSI2_CLK_N': 'CAM1_CK_N', 'CSI2_CLK_P': 'CAM1_CK_P',
 'CAM0_PWDN': 'CAM0_IO0', 'CAM0_MCLK': 'CAM0_IO1', 'CAM1_PWDN': 'CAM1_IO0', 'CAM1_MCLK': 'CAM1_IO1',
 'CAM_I2C_SCL': 'CAM0_SCL', 'CAM_I2C_SDA': 'CAM0_SDA', 'I2C2_SCL': 'CAM1_SCL_1V8', 'I2C2_SDA': 'CAM1_SDA_1V8',
 # PCIe x4 to M.2 (module TX -> AC caps -> M.2 PER, M.2 PET -> module RX)
 **{f'PCIE0_TX{i}_{p}': f'PCIE_TX{i}_{p}' for i in range(4) for p in 'NP'},
 **{f'PCIE0_RX{i}_{p}': f'PCIE_RX{i}_{p}' for i in range(4) for p in 'NP'},
 'PCIE0_CLK_N': 'PCIE_CLK_N', 'PCIE0_CLK_P': 'PCIE_CLK_P', 'PCIE0_CLKREQ~': 'PCIE_CLKREQ',
 'PCIE0_RST~': 'PCIE_RST', 'PCIE_WAKE~': 'PCIE_WAKE',
 # USB 2: USB0 -> USB-C (recovery/device), USB1 -> hub upstream
 'USB0_D_N': 'USBC_DN', 'USB0_D_P': 'USBC_DP', 'USB1_D_N': 'HUB_UP_DN', 'USB1_D_P': 'HUB_UP_DP',
 # display: DP1 as HDMI
 'DP1_TXD0_N': 'DP1_L0_N', 'DP1_TXD0_P': 'DP1_L0_P', 'DP1_TXD1_N': 'DP1_L1_N', 'DP1_TXD1_P': 'DP1_L1_P',
 'DP1_TXD2_N': 'DP1_L2_N', 'DP1_TXD2_P': 'DP1_L2_P', 'DP1_TXD3_N': 'DP1_L3_N', 'DP1_TXD3_P': 'DP1_L3_P',
 'DP1_HPD': 'HDMI_HPD_1V8', 'DP1_AUX_P': 'HDMI_SCL_1V8', 'DP1_AUX_N': 'HDMI_SDA_1V8', 'HDMI_CEC': 'HDMI_CEC_1V8',
 # audio
 'I2S0_SCLK': 'I2S_SCLK', 'I2S0_FS': 'I2S_FS', 'I2S0_DOUT': 'I2S_DOUT',
 # GbE MDI0/1 to nerv (cap-coupled, magnetics-less)
 'GBE_MDI0_N': 'MDI0_N', 'GBE_MDI0_P': 'MDI0_P', 'GBE_MDI1_N': 'MDI1_N', 'GBE_MDI1_P': 'MDI1_P',
 # hat header logic (1.8 V side of the translators)
 'UART0_TXD': 'HAT_TX_1V8', 'UART0_RXD': 'HAT_RX_1V8', 'SPI0_SCK': 'HAT_SCK_1V8', 'SPI0_MOSI': 'HAT_MOSI_1V8',
 'SPI0_MISO': 'HAT_MISO_1V8', 'SPI0_CS0~': 'HAT_CS_1V8', 'GPIO01_CLK': 'HAT_SYNC_1V8',
 'GPIO02': 'ESTOP_1V8', 'GPIO03': 'MUTE_STATUS', 'GPIO04': 'PWR_HOLD', 'GPIO05': 'PD_IRQ',
 'GPIO06': 'NTC2_HOT', 'I2C1_SCL': 'PD_SCL', 'I2C1_SDA': 'PD_SDA',
 'GPIO07_PWM': 'FAN_PWM_1V8', 'Fan_Tach_GPIO08': 'FAN_TACH',
}
rows = [l.rstrip('\n').split('\t') for l in open(os.path.join(os.path.dirname(__file__), 'orin_sodimm_pins.tsv')) if l.strip()]
toks = []
for num, name, _ in rows:
    n = name.replace('*', '~').replace('/', '_').replace('(', '_').replace(')', '')
    if n in NET:
        toks.append(f'"{num}" "{NET[n]}"')
used = {n.replace('*','~').replace('/','_') for _, n, _ in rows}
miss = [k for k in NET if k not in used]
assert not miss, miss
print('[part "U1" "nxhat:SODIMM260_ORIN" "Jetson Orin Nano/NX module (BYO)" "Connector_PCBEdge:SODIMM-260_DDR4_H4.0-5.2_OrientationStd_Socket"')
print('  #[' + '\n    '.join(' '.join(toks[i:i+6]) for i in range(0, len(toks), 6)) + ']]')
