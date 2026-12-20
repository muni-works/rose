"""rose arm, fork concept (v8, 2026-10-13: DFM + efficiency - one 3 mm stock for every plate, thin
caps, flat yoke bridge, bigger windows. v7: hybrid wrist RS02 / RS02 / RS00. v6: shoulder motor flipped onto the arm, constant-width upper arm,
roll motors inside the links, flat sheet only, hub caps over the pitch-joint cable crossings).

6 DOF: base yaw, shoulder pitch, elbow pitch, then a spherical wrist (roll, pitch, roll).
Every pitch joint is a FORK: the child link is two flat side plates that straddle its parent's
end. One plate bolts to the motor's output flange; the other rides a plain bearing on a hollow
sleeve on the joint axis. The parent holds the motor's stator ring between its own plates.
So parent and child share one centreline - no offsets, no zig-zag.

Links taper in plan: wide where they straddle the joint behind them, narrow where they hold the
motor ahead. Each link is two side plates + 2020 bars along their inner edges + flat recessed
covers top and bottom (a closed box for torsion, but the side plates are what you see).

Cables:
  pitch joints  through the hollow sleeve, ON the axis: the cable only twists. No loop.
  roll / yaw    a clock-spring cassette coaxial with the joint, inside the base drum or the
                wrist yoke. Hidden.

Run:  python3 arm/rose_fork.py [pose.json] > out.loon
"""
import json
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import rose_arm_geom as Gm
from rose_arm_geom import add, sub, mul, dot, cross, norm, unit, rot, mv, mm_, I3, rect_outline, prim_loon, circle_outline

# ---------------------------------------------------------------- parts (m)
RS06 = dict(d=0.088, L=0.064, kg=0.621)


def motor(d, L, nose_d, nose_L, kg, back, out, front):
    """A RobStride motor as the fork sees it (m). The output face is at the end of a smaller 'nose'
    that stands nose_L proud of the front mounting face. Patterns are (count, bolt-circle D, clearance D).
    v9 (2026-10-13): every motor is BACK-mounted to its holder - the front patterns sit too close to
    the nose for a flat plate to keep a web (RS04: Ø106 bolt circle round a Ø98 nose)."""
    return dict(d=d, L=L, nose_d=nose_d, nose_L=nose_L, kg=kg, back=back, out=out, front=front)


# from the user manuals' drawings + STEP (INTERFACES.md)
RS04 = motor(0.120, 0.0522, 0.098, 0.0132, 1.420, back=(10, 0.106, 0.0045), out=(8, 0.036, 0.0055), front=(10, 0.106, 0.0045))
RS02 = motor(0.0785, 0.0415, 0.065, 0.028, 0.380, back=(4, 0.052, 0.0045), out=(6, 0.024, 0.0045), front=(9, 0.073, 0.0034))
RS00 = motor(0.057, 0.051, 0.035, 0.001, 0.310, back=(4, 0.038, 0.0034), out=(6, 0.027, 0.0034), front=(6, 0.050, 0.0034))
# RobStride EduLite 05 (EL05), from the EL series sheet (2026-09-22) and the EL05 manual (260713) in robstride_assets:
# Ø46 x 44, output stands 3 mm proud; back 4-M3 (8 deep) on Ø38.5, NOT evenly spaced: two pairs 74° apart
# (±37° off one axis, read off the drawing as 53/127/233/307° - check on the motor in hand before cutting); output 6-M4 (3 deep) on Ø24 with a Ø17.7 spigot and 3 x Ø4 pins;
# front ring 8-M3 (6 deep) on Ø41.5. nose_d 0.030 is read off the drawing, not dimensioned.
EDU05 = motor(0.046, 0.044, 0.030, 0.003, 0.242, back=(4, 0.0385, 0.0034, tuple(math.radians(a) for a in (53, 127, 233, 307))), out=(6, 0.024, 0.0045), front=(8, 0.0415, 0.0034))
# RobStride 03 (2026-12-18, lymb max wrist), from the RS03 user manual (261013) drawing + RobStride's STEP (robstride_assets):
# can Ø96 with 8 lugs to r 53.6 (d below is the lug circle, so lobes and walls clear them); 54.1 body + a Ø70 pilot 2.5 proud
# (the output face); output 6-M4 (6 deep) on Ø30.36 with 3 x Ø4 pins; mounting 8-M4 (8 deep) on Ø98 in the lugs, on the
# OUTPUT side - the only mounting pattern the drawing gives (the back is a Ø79.5 cover on 4 screws). So the RS03 is
# FRONT-mounted (front_mount): the holder plate sits on the lug face round the pilot, and the driven link stands off the
# output on a spacer past it. 'back' repeats the front pattern only so older code paths keep a pattern. 880 g (vendor).
RS03 = motor(0.107, 0.0566, 0.070, 0.0025, 0.880, back=(8, 0.098, 0.0045), out=(6, 0.03036, 0.0045), front=(8, 0.098, 0.0045))
RS03['front_mount'] = True
# v5: RS04 at base yaw, shoulder, elbow. v7: hybrid wrist RS02 / RS02 / RS00. Three motor models.
J1M, J2M, J4M = RS04, RS04, RS04
J5M, J6M, J7M = RS02, RS02, RS00
# (peak, stall-continuous) N.m from the manuals; RS02 / RS00 stall scaled from rated by RS06's 8/11 - ESTIMATES
RATING = {id(RS04): (120.0, 25.0), id(RS02): (17.0, 4.4), id(RS00): (14.0, 3.6),
          id(RS03): (60.0, 12.5),   # RS03: 60 peak (manual); 12.5 = its 20 N.m rated x RS04's stall / rated (25 / 40) - ESTIMATE
          id(EDU05): (6.0, 1.1)}   # EL05: 6 N.m peak; 1.1 N.m is the sheet's stall-rated load (150 x 150 Al plate)
NAME = {id(RS04): 'RS04', id(RS02): 'RS02', id(RS00): 'RS00', id(EDU05): 'EL05', id(RS03): 'RS03'}

# ROSE_ARM=mini: the K1-scale arm (2026-10-16). Same three motor models as the full arm, one joint
# fewer: RS02 base yaw, RS04 shoulder (an RS02 can't hold the arm at any length - sweep in PR #6),
# RS02 elbow, RS00 wrist pitch and tool roll; no forearm roll. 150 / 110 mm. The elbow binds.
SIZE = os.environ.get('ROSE_ARM', 'full')
# ROSE_ARM=lymb-mini (2026-12-16): the lymb mini product - v10 kinematics at 220 / 150 mm, bare, with a nub.
# (Cam, 2026-12-16: elbow out 15 mm from 205 / 165, same 370 mm reach - skinned it holds 0.66 kg, was 0.58.)
# J1 EL05, J2 twin RS02, J3 RS02 (an EL05 or RS00 can't take the elbow's load swung sideways), J4 RS00,
# J6 / J7 EL05. Each setting stays overridable by its own ROSE_ARM_* variable.
# J1's EL05 output bearing carries the arm's overturning moment: ~5 N.m empty, ~8 N.m with 0.6 kg straight out,
# plus ~35 N axial. RobStride rates no output bearing. Gate: bench the EL05 in hand at 10 N.m (1.25x) of
# bending for an hour, then check play; if it fails, J1 becomes an RS02 (ROSE_ARM_MOTORS=RS02,...), the same
# motor that already carries the forearm's bending at the full arm's J3.
# ROSE_ARM=lymb-mini (2026-12-18, Cam: "there should only be one mini. the body mini is the mini"): the one lymb mini is
# the arm first drawn for rose's ~1.0 m body (the rose session's board, "simpler: no wrist pitch (361)"). No wrist pitch
# (J6 bolted, its drum and yoke gone): J4's output knuckle tubes straight into J7's back flange. 175 mm J2 -> J4, 186 mm
# J4 -> the nub's face (361). J1 is an RS03: it carries the whole arm as rose's shoulder pitch (the desk's yaw too).
# ROSE_ARM_LEN's 2nd value is J4 -> the tool face under ROSE_ARM_NO_J6. On rose: ROSE_ARM_PEDESTAL=0
# (ROSE_ARM=lymb-mini-body still works and sets it). ROSE_ARM=lymb-mini-j6 is the retired 6-DOF desk mini (220/150).
if SIZE == 'lymb-mini-body':
    os.environ.setdefault('ROSE_ARM_PEDESTAL', '0')
    SIZE = 'lymb-mini'
if SIZE == 'lymb-mini':
    for k, v in (('ROSE_ARM_LEN', '175,186'), ('ROSE_ARM_MOTORS', 'RS03,RS02,RS00,RS00,EDU05,EDU05'), ('ROSE_ARM_NO_J6', '1'),
                 ('LYMB_ID_TUBE_M', '2.2')):   # 2.2 mm skin standoff: the 1.2 mm printed wall clears J3's output flange
        os.environ.setdefault(k, v)
if SIZE == 'lymb-mini-j6':
    SIZE = 'lymb-mini'
LYMB_MINI = SIZE == 'lymb-mini'
if LYMB_MINI:
    for k, v in (('ROSE_ARM_LEN', '220,150'), ('ROSE_ARM_TWIN_SH', '1'), ('ROSE_ARM_J3', 'RS02'),
                 ('ROSE_ARM_MOTORS', 'EDU05,RS02,RS00,RS00,EDU05,EDU05'), ('ROSE_ARM_BARE', '1'), ('ROSE_ARM_TOOL', 'nub'),
                 # skin (2026-12-16): drums at J4 / J6 grown to 46 / 40 mm radius and the sleeve slimmed into the elbow,
                 # so the skinned mini folds like the lymb - J2 -130..20, J4 +-115, J6 +-105 (was -110..0, +-40, +-75)
                 ('LYMB_RP_J4', '46'), ('LYMB_RP_J6', '40'), ('LYMB_ELBOW_K', '0.55'),
                 ('LYMB_RP_J2', '58'),
                 ('LYMB_ID_FORE_K', '0.9')):   # B: round links, drums 58 / 46 / 40   # 2026-12-17 sleek skin (slim bicep): J2's forward swing +15, the drums step 58 / 46 / 40
        os.environ.setdefault(k, v)
    SIZE = 'v10'
# ROSE_ARM_FRAME=bones (2026-12-16): the Z1-style frame past J2 - no skin, no fork plates. Each joint is a
# SendCutSend 3-axis billet 6061 knuckle (a face plate bolted to the motor's back or output, a wall beyond the
# can, a tube socket on the arm axis); links are SendCutSend laser-cut round 6061 tube, cross-bolted into the
# sockets through laser-cut holes (2 x M4 per end; clocking set by the holes, no bonding jig). Base and turret
# stay the laser-cut plates. Bare by default (ROSE_ARM_BARE=0: skinned, e.g. on Rose). Tubes from SCS's round list only: 25.4 x 1.6, 38.1 x 1.65, 50.8 x 3.18.
# 2026-12-16 (Cam): bones is the lymb line's frame - the default for ROSE_ARM=v10 / lymb-mini; ROSE_ARM_FRAME=fork for the old one.
FRAME = os.environ.get('ROSE_ARM_FRAME', 'kit' if SIZE == 'v10' else 'fork')   # Cam, 2026-12-16: kit for proto #1 (bones: the billet option)
# ROSE_ARM_FRAME=kit (2026-12-16, Cam: the lymb line's frame, default): bones built flat. Every knuckle is laser-cut 1/4" 6061 - a face
# plate on the motor, a wall plate beyond the can, a tongue on the arm axis - tab-and-slot, bolted; every link
# is the one 38.1 x 1.65 tube, its slotted ends taking the tongues' tabs (the laser sets alignment and clocking).
# No billet, no jig: one laser house (sheet + tube) and one print house (skin).
KIT = FRAME == 'kit'
BONES = FRAME in ('bones', 'kit')
if BONES:   # bare by default; ROSE_ARM_BARE=0 puts the v10.8 skin over the bones (it lofts round each link's own parts)
    os.environ.setdefault('ROSE_ARM_BARE', '1')
if SIZE == 'mini':
    J1M, J2M, J4M = RS02, RS04, RS02
    J5M, J6M, J7M = RS00, RS00, RS00
if os.environ.get('ROSE_ARM_MOTORS'):      # e.g. RS02,RS02,RS02,RS00,RS00,RS00 for J1,J2,J4,J5,J6,J7
    J1M, J2M, J4M, J5M, J6M, J7M = (globals()[n] for n in os.environ['ROSE_ARM_MOTORS'].split(','))
EDU = dict(d=0.046, L=0.044, kg=0.242)
T_PL = 0.003175       # every plate, cover, disc and bridge: one 1/8" (3.175 mm) 5052 stock - SendCutSend and local supply
T_FOOT = 0.00635      # 1/4" foot
R_FOOT, R_FOOT_BOLTS = (0.085, 0.070) if os.environ.get('ROSE_ARM') == 'mini' else (0.115, 0.095)
if SIZE == 'v10':   # v10 and lymb-mini
    R_FOOT, R_FOOT_BOLTS = 0.085, 0.072     # v10.2: the foot hides inside the desk puck / the torso flank
T_CV = T_PL
T_PB = T_PL
GAP = 0.002
BAR = 0.020

Z_SH = 0.200          # shoulder axis height
UPPER = 0.260
FORE = 0.220          # elbow to wrist centre
Z_TURRET = 0.120      # J1 output height
if SIZE == 'mini':
    Z_SH, UPPER, FORE, Z_TURRET = 0.150, 0.150, 0.110, 0.075
# ROSE_ARM=v10 (2026-10-20): one arm for the desk and the H2-class humanoid. The roll moves from the
# forearm (J5) to the upper arm (J3, an RS02 cartridge just past the shoulder): J1 yaw / J2 pitch /
# J3 upper-arm roll / J4 elbow / J6 wrist pitch / J7 tool roll - the humanoid's shoulder pitch / roll
# / upper-arm yaw / elbow chain when J1 is turned to a lateral axis. 300 / 200 mm. Short turret
# (J2 axis 126 mm off the J1 back face, the least that clears the RS04 lobe over the turret disc);
# on the desk a fixed 68 mm pedestal under the foot puts J2 back at 200 mm over the table.
V10 = SIZE == 'v10'
J3M = globals()[os.environ.get('ROSE_ARM_J3', 'RS02')]   # v10 upper-arm roll; lymb-mini: RS00
X3_CP = 0.105          # upper arm end plate (J3's back face on its far side): clear of the turret's corners
H_UP, TABS_UP = 0.034, (-0.018, 0.018)     # proximal upper-arm plates, half height
H_UD, TABS_UD, H_UDCV = 0.040, (-0.020, 0.020), 0.030   # distal upper arm (elbow holder) + its covers
FLANGE_D = 0.009       # v10.4: distal plates (fore, yoke, wrist) keep 9 mm flanges over their windows (>= 1.5 t web)
PED_WALL = 0.110      # v10.4: adapter / pedestal tube wall width (open corners, r 85 max about J1)
TOWER_NECK = 0.034    # v10.3: turret tower neck half-width (in-plane bending of the neck adds ~0.15 mm at the flange)
PED_H, PED_S = float(os.environ.get('ROSE_ARM_PED_H', 0.045)), 0.130   # desk pedestal under the foot: height, square tube side (0.0363 on the body: the chest adapter)
PEDESTAL = V10 and os.environ.get('ROSE_ARM_PEDESTAL', '1') == '1'   # ROSE_ARM_PEDESTAL=0: the body build
if V10:
    Z_SH, UPPER, FORE = 0.132, 0.300, 0.200
if os.environ.get('ROSE_ARM_ZSH'):        # shoulder axis height over the foot (m) - shorter turret for a body mount
    Z_SH = float(os.environ['ROSE_ARM_ZSH'])
# ROSE_ARM_TWIN_SH=1: two J2 motors back to back on a centre web in the upper arm's shoulder lobe,
#   outputs facing out to both turret plates - the fork's bushing side becomes a second drive.
# ROSE_ARM_NO_J5=1: no forearm roll - the J6 holder plates tab straight into the forearm's end plate (5 DOF).
TWIN_SH = os.environ.get('ROSE_ARM_TWIN_SH') == '1'
# lymb max (2026-12-18): v10 + twin RS04 shoulder (ROSE_ARM=v10 ROSE_ARM_TWIN_SH=1). Its wrist pitch is the RS03
# (LYMB_MAX_RS03=0 puts back the RS02 proxy). The lymb and lymb mini are untouched by this.
MAX = SIZE == 'v10' and TWIN_SH and not LYMB_MINI and not os.environ.get('ROSE_ARM_MOTORS')
if MAX and os.environ.get('LYMB_MAX_RS03', '1') == '1':
    J6M = RS03
if SIZE == 'v10' and not LYMB_MINI and not os.environ.get('ROSE_ARM_MOTORS') and not os.environ.get('ROSE_ARM_J3'):
    # 2026-12-18 (Cam: "all of the above", then "do 1-4"): the max's and the pro's upper-arm roll is an RS04. With the
    # RS02, forearm swung out level to the side: max -0.23 kg, pro 0.17 kg (below its 1 kg rating); straight out never loads J3
    J3M = RS04
NO_J5 = os.environ.get('ROSE_ARM_NO_J5', '1' if SIZE in ('mini', 'v10') else '0') == '1'
# ROSE_ARM_J5=RS03 (2026-12-18, Cam: "Yes, model J5 RS03" - a 7th DOF for the max): a live forearm roll on that motor. In
# the kit frame the forearm tube ends in J5's back flange; J5's output flange necks into J6's knuckle (the yoke).
if os.environ.get('ROSE_ARM_J5'):
    J5M, NO_J5 = globals()[os.environ['ROSE_ARM_J5']], False
elif MAX and os.environ.get('LYMB_MAX_J5', '1') == '1':   # 2026-12-18 (Cam: "RS02 at J5"): the max is 7 DOF - an RS02 forearm
    J5M, NO_J5 = RS02, False                                # roll, centred in the forearm (LYMB_MAX_J5=0: the 6-DOF max)
    os.environ.setdefault('ROSE_ARM_J5_AT', 'mid')          # both necks ~12 mm: room for their T-nut slots
    if not os.environ.get('ROSE_ARM_LEN'):                  # 7 mm from the upper arm to the forearm: same 639 mm reach
        UPPER, FORE = 0.293, 0.207
# ROSE_ARM=v10 LYMB_V11=1 (2026-12-19, Cam: "that's the one" - study/v11-architecture/T2_SPEC.md): the v11 lymb, T2 cup
# joints. 7 DoF on the max's layout with a single, centred J2: J1 / J2 RS04, J3 RS03 (cartridge centre x 128), J4 RS03,
# J5 RS02 (live, centre 115 mm past the elbow, in the forearm belly), J6 RS02, J7 RS00 + nub. The shoulder axis rises to
# 150 mm so the upper's r 71 knob clears a short neck (saddle r 76) over the J1 puck. Skin: skin_v11.py. v10 / max untouched.
V11 = SIZE == 'v10' and os.environ.get('LYMB_V11') == '1' and not LYMB_MINI and not TWIN_SH
if V11:
    J3M, J4M, J5M, J6M, NO_J5 = RS03, RS03, RS02, RS02, False
    os.environ.setdefault('ROSE_ARM_J5_AT', '0.115')
    if not os.environ.get('ROSE_ARM_ZSH'):
        Z_SH = 0.150
if os.environ.get('ROSE_ARM_LEN'):         # upper,fore in mm
    UPPER, FORE = (float(v) / 1e3 for v in os.environ['ROSE_ARM_LEN'].split(','))
JAW = 0.075 if SIZE != 'mini' else 0.050   # jaw length past the gripper motor
# ROSE_ARM_TOOL=nub: no gripper - a nub (tool-changer face) on J7. The lymb line ships this way (gryp sold apart).
NUB = os.environ.get('ROSE_ARM_TOOL', 'gripper') == 'nub'
NUB_L = 0.012
W = UPPER + FORE      # wrist centre x
NO_J6 = os.environ.get('ROSE_ARM_NO_J6') == '1'
if NO_J6:   # no wrist pitch: FORE is J4 -> the nub's face; W is J7's back flange (the far face J7 bolts to)
    assert NUB, 'ROSE_ARM_NO_J6 is built for the nub tool'
    W = UPPER + FORE - NUB_L - 2 * T_PL - J7M['L']
R_LOBE6 = RS06['d'] / 2 + 0.006
R_LOBE_SH = J2M['d'] / 2 + 0.006     # shoulder lobe
R_LOBE_EL = J4M['d'] / 2 + 0.006     # elbow lobe
if V10:
    R_LOBE_EL = J4M['d'] / 2 + 0.002  # v10.4: a slimmer elbow lobe (back-pattern web 6.75 mm) so the J4 ring reads smaller than J2's
R_LOBE0 = RS00['d'] / 2 + 0.006
R_LOBE5 = J5M['d'] / 2 + 0.006       # forearm tip round the J5 roll motor
R_LOBE6W = J6M['d'] / 2 + 0.006      # wrist-pitch lobe

# v9 stack-up of a pitch joint along its axis (y). The holder bolts the motor's BACK face to plate B.
# Plate A of the holder is a clearance plate round the nose, its outer face 1 mm short of the output.
# The straddler bolts plate A to the output through a 3 mm spacer disc; plate B rides a bushing on
# the sleeve. Both A-side and B-side plate-to-plate gaps are 4 mm (finger-safe, ISO 13857).
#   +y:  motor nose ... output face | spacer disc 3 | straddler A
#        holder A (around the nose, outer face at output - 1 mm)
#   -y:  back face | holder B | CABLE_GAP 4 | straddler B | hub cap
SPACER_T = T_PL
CABLE_GAP = 0.004
SPACER_GAP = 0.004    # A side: holder A outer face to straddler A inner face (1 + spacer 3)


def joint_y(m):
    """(holder A, straddler A, holder B, straddler B) centre-plane |y|, and (y_out, y_back), for motor m.
    The motor is placed so the holder's two plates sit symmetrically about y = 0."""
    a = (m['L'] + T_PL + 0.001) / 2                  # output face y
    y_back = a - m['L']
    pa = a - 0.001 - T_PL / 2
    ca = a + SPACER_T + T_PL / 2
    pb = -y_back + T_PB / 2
    cb = pb + T_PB / 2 + CABLE_GAP + T_PB / 2
    return pa, ca, pb, cb, a, y_back


SH_PA, SH_CA, SH_PB, SH_CB, SH_OUT, SH_BACK = joint_y(J2M)   # shoulder: upper holds J2, turret straddles
if TWIN_SH:   # centre web T thick on y = 0, each motor's back on one face; the stack is mirror-symmetric
    SH_BACK = T_PL / 2
    SH_OUT = SH_BACK + J2M['L']
    SH_PA = SH_PB = SH_OUT - 0.001 - T_PL / 2
    SH_CA = SH_CB = SH_OUT + SPACER_T + T_PL / 2
EL_PA, EL_CA, EL_PB, EL_CB, EL_OUT, EL_BACK = joint_y(J4M)   # elbow: upper holds J4, forearm straddles
EL_SPACER_T = SPACER_T
if J4M is not J2M and not TWIN_SH:
    # A shorter elbow motor than the shoulder's: keep the upper arm's plates flat and parallel at the
    # shoulder's spacing. J4's back bolts to plate B like J2's; the forearm straddles at the shoulder's
    # spacing and plate A of the forearm reaches the shorter motor's output through a thicker spacer.
    EL_PA, EL_CA, EL_PB, EL_CB, EL_BACK = SH_PA, SH_CA, SH_PB, SH_CB, SH_BACK
    EL_OUT = EL_BACK + J4M['L']
    EL_SPACER_T = EL_CA - T_PL / 2 - EL_OUT
WR_PA, WR_CA, WR_PB, WR_CB, WR_OUT, WR_BACK = joint_y(J6M)   # wrist pitch: yoke holds J6, wrist straddles
WR_SP = 0.0
if J6M.get('front_mount'):
    # the yoke's face plate sits on the lug face (output - pilot) and stands KT - pilot past the output; the wrist's
    # output plate stands off the output on a spacer disc so it clears that plate by 4 mm (finger-safe, as elsewhere)
    WR_SP = float(os.environ.get('ROSE_ARM_KIT_T', '0.00483')) - J6M['nose_L'] + SPACER_GAP
Y_FORE_DIST = J5M['d'] / 2 + GAP + T_PL / 2 + 0.0005         # forearm tip encloses the J5 roll motor
if V10:
    Y_FORE_DIST = EL_CA                                         # v10: no J5 - the forearm is its two straddler plates
Y_UPPER = SH_PA
Y_UPPER_DIST = Y_UPPER
Y_YOKE, Y_WRIST = WR_PA, WR_CA
Y_FORE_PROX = EL_CA

LINKS = [  # name, joint, parent, axis, origin
    ('base', None, None, None, (0.0, 0.0, 0.0)),
    ('turret', 'J1_yaw', 'base', (0, 0, 1), (0.0, 0.0, Z_TURRET)),
    ('upper', 'J2_sho_pitch', 'turret', (0, 1, 0), (0.0, 0.0, Z_SH)),
    ('fore', 'J4_elbow', 'upper', (0, 1, 0), (UPPER, 0.0, Z_SH)),
    ('yoke', 'J5_fore_roll', 'fore', (1, 0, 0), (W - 0.070, 0.0, Z_SH)),
    ('wrist', 'J6_wrist_pitch', 'yoke', (0, 1, 0), (W, 0.0, Z_SH)),
    ('tool', 'J7_tool_roll', 'wrist', (1, 0, 0), (W + 0.040, 0.0, Z_SH)),
]
if V10:
    if FRAME == 'kit':   # 2026-12-18 (lymb-mini-body, 175 mm): a short upper arm pulls J3 in toward J2, so a 12 mm neck still fits
        _kt = float(os.environ.get('ROSE_ARM_KIT_T', '0.00483'))   # between J3's output flange and J4's wall (at 175 the neck ran backwards)
        X3_CP = min(X3_CP, UPPER - J4M['d'] / 2 - 0.004 - 2 * _kt - 0.012 - T_PL - J3M['L'])
    if V11:   # T2_SPEC: the J3 RS03 cartridge centred at x 128 (the shell's J3 seam is at x 95, just behind it)
        X3_CP = 0.128 - T_PL - J3M['L'] / 2
    X3_OUT = X3_CP + T_PL + J3M['L']        # J3 output face = the distal upper arm's bridge plate
    LINKS = [
        ('base', None, None, None, (0.0, 0.0, 0.0)),
        ('turret', 'J1_yaw', 'base', (0, 0, 1), (0.0, 0.0, Z_TURRET)),
        ('upper', 'J2_sho_pitch', 'turret', (0, 1, 0), (0.0, 0.0, Z_SH)),
        ('upperd', 'J3_upper_roll', 'upper', (1, 0, 0), (X3_OUT, 0.0, Z_SH)),
        ('fore', 'J4_elbow', 'upperd', (0, 1, 0), (UPPER, 0.0, Z_SH)),
        ('yoke', 'J5_fore_roll', 'fore', (1, 0, 0), (W - 0.070, 0.0, Z_SH)),   # bolted (NO_J5)
        ('wrist', 'J6_wrist_pitch', 'yoke', (0, 1, 0), (W, 0.0, Z_SH)),
        ('tool', 'J7_tool_roll', 'wrist', (1, 0, 0), (W + 0.040, 0.0, Z_SH)),
    ]
ORIGIN = {l[0]: l[4] for l in LINKS}


def fk(q):
    T = {}
    for name, joint, parent, axis, o in LINKS:
        if parent is None:
            T[name] = (I3, o)
            continue
        Rp, tp = T[parent]
        t = add(mv(Rp, sub(o, ORIGIN[parent])), tp)
        a = 0.0 if ((NO_J5 and joint == 'J5_fore_roll') or (NO_J6 and joint == 'J6_wrist_pitch')) else q.get(joint, 0.0)   # bolted joints
        T[name] = (mm_(Rp, rot(axis, a)), t)
    return T


def xf(T, link, p):
    R, t = T[link]
    return add(mv(R, sub(p, ORIGIN[link])), t)


def xd(T, link, d):
    return mv(T[link][0], d)


# ---------------------------------------------------------------- shape builders
def capsule(L, r1, r2):
    """Tapered capsule outline in (s, z): circle r1 at s=0, r2 at s=L, outer tangents. Clockwise."""
    c = (r1 - r2) / L
    th = math.acos(max(-1.0, min(1.0, c)))
    p1t = (r1 * math.cos(th), r1 * math.sin(th))
    p2t = (L + r2 * math.cos(th), r2 * math.sin(th))
    p2b, p1b = (p2t[0], -p2t[1]), (p1t[0], -p1t[1])
    return [('line', p1t, p2t), ('arc', p2t, p2b, (L, 0.0), False),
            ('line', p2b, p1b), ('arc', p1b, p1t, (0.0, 0.0), False)]


def tower(r, foot_w, h):
    """Turret plate in (x, z) about the shoulder axis: a lobe on top, tangent flanks down to a foot."""
    import rose_arm_loon as LG
    fl, fr = (-foot_w / 2, -h), (foot_w / 2, -h)
    tl = LG._tangent(fl, (0.0, 0.0), r, upper=True)
    tr = LG._tangent(fr, (0.0, 0.0), r, upper=True)
    return [('line', fl, fr), ('line', fr, tr), ('arc', tr, tl, (0.0, 0.0), True), ('line', tl, fl)]


def plate(link, mat, p0, p1, z, yo0, yo1, r0, r1, side, t=T_PL, keep0=0.0, keep1=0.0, holes=(), hmax=1.0):
    """A fork side plate from joint p0 to p1 (x), centre plane at y = side*yo0 .. side*yo1, lobes r0, r1.
    keep0 / keep1: radius round each lobe centre that the lightening window must stay outside of.
    holes: extra cut-outs in the plate's own (s, z) coordinates - bolt patterns, bores, slots."""
    a = (p0, side * yo0, z)
    b = (p1, side * yo1, z)
    d = unit(sub(b, a))
    L = norm(sub(b, a))
    n = unit(cross((0, 0, 1), d))
    o = add(a, mul(n, t / 2 * side))
    return (link, mat, o, d, (0.0, 0.0, 1.0), capsule(L, r0, r1), mul(n, -t * side),
            windows(L, r0, r1, keep0, keep1, t, hmax) + list(holes))


def circ(cs, cz, r):
    """A round hole at (cs, cz) in a plate's own coordinates."""
    return [('arc', (cs + r, cz), (cs - r, cz), (cs, cz), True), ('arc', (cs - r, cz), (cs + r, cz), (cs, cz), True)]


def rect(cs, cz, ls, lz):
    """A rectangular slot centred at (cs, cz), ls x lz."""
    x0, x1, z0, z1 = cs - ls / 2, cs + ls / 2, cz - lz / 2, cz + lz / 2
    return [('line', (x0, z0), (x1, z0)), ('line', (x1, z0), (x1, z1)), ('line', (x1, z1), (x0, z1)), ('line', (x0, z1), (x0, z0))]


def nose_bore(m):
    """Holder plate A's centre bore. It rings the nose when the nose stands proud enough to hold the plate
    (T + 1 mm); a short-nosed motor (EL05: 3 mm) gets a plate that clears its body instead."""
    return (m['nose_d'] if m['nose_L'] >= T_PL + 0.001 else m['d']) / 2 + 0.002


def pattern(cs, cz, pat, phase=None):
    """A motor bolt pattern (count, bolt-circle D, clearance D[, hole angles]) centred at (cs, cz).
    With a 4th element the holes sit at those angles (rad) plus phase, not evenly spaced."""
    n, bc, dh = pat[:3]
    if len(pat) > 3:
        ph = 0.0 if phase is None else phase
        return [circ(cs + bc / 2 * math.cos(ph + a), cz + bc / 2 * math.sin(ph + a), dh / 2) for a in pat[3]]
    ph = math.pi / n if phase is None else phase
    return [circ(cs + bc / 2 * math.cos(ph + 2 * math.pi * k / n), cz + bc / 2 * math.sin(ph + 2 * math.pi * k / n), dh / 2)
            for k in range(n)]


SLOT_L, TAB_L = 0.0104, 0.010     # tab-and-slot: 10 mm tabs, slots 0.4 mm long and 0.2 mm wide over


FLANGE = 0.014        # v8: solid plate above and below each window (stress < 10 MPa; >= 1.5 t web rule)
RIB = 0.012           # v8: web left between two windows


def stadium(s0, s1, h):
    """Horizontal stadium window from s0 to s1, half-height h, in (s, z). Clockwise."""
    a, b = s0 + h, s1 - h
    if b <= a:
        return None
    return [('line', (a, h), (b, h)), ('arc', (b, h), (b, -h), (b, 0.0), False),
            ('line', (b, -h), (a, -h)), ('arc', (a, -h), (a, h), (a, 0.0), False)]


def circle_hole(cx, r):
    return [('arc', (cx + r, 0.0), (cx - r, 0.0), (cx, 0.0), True), ('arc', (cx - r, 0.0), (cx + r, 0.0), (cx, 0.0), True)]


def windows(L, r0, r1, keep0=0.0, keep1=0.0, t=T_PL, hmax=1.0, flange=None):
    """One stadium window between the lobes, outside the keep radius round each lobe centre (bolt
    patterns and bores live inside it). Every web >= max(1.5 t, 4 mm)."""
    web = max(1.5 * t, 0.004)
    s0 = max(r0 * 0.55, keep0) + web + 0.002
    s1 = L - max(r1 * 0.55, keep1) - web - 0.002
    h = min(min(r0, r1) - (FLANGE if flange is None else flange), (s1 - s0) / 2, hmax)
    if h >= 0.008:
        w = stadium(s0, s1, h)
        if w:
            return [w]
    return []


MOTOR_CLEAR = 0.010   # bars and covers stop this far outside the motor at either end


def bars_and_covers(link, p0, p1, z, yo0, yo1, h, r0=0.04, r1=0.04):
    """2020 bars along the inner bottom edge of each plate, plus recessed covers. They start and stop
    MOTOR_CLEAR outside the motors at the two ends (radii r0, r1), so a fold never brings a motor
    into a cover."""
    out = []
    xa, xb = p0 + r0 + MOTOR_CLEAR, p1 - r1 - MOTOR_CLEAR
    f = lambda x: yo0 + (yo1 - yo0) * (x - p0) / (p1 - p0)
    for side in (1, -1):
        for zs in (-1,):           # v2: bottom corners only - the cable runs in their inner slot
            ya = side * (f(xa) - T_PL / 2 - GAP - BAR / 2)
            yb = side * (f(xb) - T_PL / 2 - GAP - BAR / 2)
            zc = z + zs * (h - BAR / 2)
            d = unit((xb - xa, yb - ya, 0.0))
            out.append((link, 'bar', (xa, ya, zc), (0.0, 0.0, 1.0), cross((0.0, 0.0, 1.0), d) if False else unit(cross(d, (0.0, 0.0, 1.0))),
                        [('line', (-BAR / 2, -BAR / 2), (BAR / 2, -BAR / 2)), ('line', (BAR / 2, -BAR / 2), (BAR / 2, BAR / 2)),
                         ('line', (BAR / 2, BAR / 2), (-BAR / 2, BAR / 2)), ('line', (-BAR / 2, BAR / 2), (-BAR / 2, -BAR / 2))],
                        (xb - xa, yb - ya, 0.0)))
    for zs in (1, -1):
        zc = z + zs * (h - 0.002) if zs > 0 else z + zs * (h - BAR - 0.001)
        ya, yb = f(xa) - T_PL / 2 - GAP - 0.004, f(xb) - T_PL / 2 - GAP - 0.004
        ol = [('line', (xa, -ya), (xb, -yb)), ('line', (xb, -yb), (xb, yb)), ('line', (xb, yb), (xa, ya)), ('line', (xa, ya), (xa, -ya))]
        out.append((link, 'cover', (0.0, 0.0, zc - (T_CV if zs > 0 else 0.0)), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), ol, (0.0, 0.0, T_CV)))
    return out


def cyl(link, mat, a, b, r):
    return Gm.cylinder(link, mat, a, b, r)


def shell(link, mat, z0, z1, r, t=0.002):
    """A thin-walled drum: an outer cylinder with the inner one taken out (sheet rolled or spun)."""
    outer = Gm.cylinder(link, mat, (0, 0, z0), (0, 0, z1), r)
    inner = circle_outline(r - t)
    return outer + ([inner],)


def collar(link, mat, xa, xb, z, r_in, r_out, t=0.002):
    """An annular housing round a roll motor: a 2 mm shell; the clock-spring cassette lives inside it."""
    outer = Gm.cylinder(link, mat, (xa, 0, z), (xb, 0, z), r_out)
    return outer + ([circle_outline(r_out - t)],)


def disc(link, mat, x_or_y_or_z, axis, r, t, holes=(), c=(0.0, 0.0)):
    """A flat round 3 mm part normal to `axis` ('x', 'y' or 'z') at that coordinate, centred on the
    arm axis line (x axis at Z_SH for x/y normals, the base axis for z)."""
    ol = [('arc', (c[0] + r, c[1]), (c[0] - r, c[1]), c, True), ('arc', (c[0] - r, c[1]), (c[0] + r, c[1]), c, True)]
    if axis == 'z':
        return (link, mat, (0.0, 0.0, x_or_y_or_z), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), ol, (0.0, 0.0, t), list(holes))
    if axis == 'y':
        return (link, mat, (c[0], x_or_y_or_z, Z_SH), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0),
                [('arc', (r, 0.0), (-r, 0.0), (0.0, 0.0), True), ('arc', (-r, 0.0), (r, 0.0), (0.0, 0.0), True)], (0.0, t, 0.0), list(holes))
    if axis == 'x':
        return (link, mat, (x_or_y_or_z, 0.0, Z_SH), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), ol, (t, 0.0, 0.0), list(holes))
    raise ValueError(axis)


def bhole(m):
    """Centre hole in a holder's plate B, inside the motor's back bolt circle."""
    return 0.045 if m is RS04 else m['back'][1] / 2 - m['back'][2] - 0.0032


def spacer(link, x, y0, pat, t=None):
    """The 3 mm spacer disc a straddler's plate A bolts to the motor output through (normal y)."""
    r = pat[1] / 2 + pat[2] + 0.005
    ol = [('arc', (r, 0.0), (-r, 0.0), (0.0, 0.0), True), ('arc', (-r, 0.0), (r, 0.0), (0.0, 0.0), True)]
    return (link, 'sheet' if t is None else 'collar', (x, y0, Z_SH), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0), ol, (0.0, t or SPACER_T, 0.0), pattern(0.0, 0.0, pat))


def motor_prims(link, m, along, at, y_or_x_back, sign=1):
    """Motor body + nose. along: 'y' (pitch joints, output toward +y) or 'x' / 'z' (inline, output toward +)."""
    L, nL = m['L'], m['nose_L']
    b0 = y_or_x_back
    b1 = b0 + sign * (L - nL)
    o1 = b0 + sign * L
    if along == 'y':
        x = at
        return [cyl(link, 'actuator', (x, b0, Z_SH), (x, b1, Z_SH), m['d'] / 2), cyl(link, 'actuator', (x, b1, Z_SH), (x, o1, Z_SH), m['nose_d'] / 2)]
    if along == 'x':
        return [cyl(link, 'actuator', (b0, 0, Z_SH), (b1, 0, Z_SH), m['d'] / 2), cyl(link, 'actuator', (b1, 0, Z_SH), (o1, 0, Z_SH), m['nose_d'] / 2)]
    return [cyl(link, 'actuator', (0, 0, b0), (0, 0, b1), m['d'] / 2), cyl(link, 'actuator', (0, 0, b1), (0, 0, o1), m['nose_d'] / 2)]


def tabbed_rect(x0, x1, y0, y1, tabs_y0, tabs_y1, depth):
    """A rectangle with 10 mm tabs sticking out `depth` past its y0 and y1 edges at the given x's."""
    pts = [(x0, y0)]
    for tx in sorted(tabs_y0):
        pts += [(tx - TAB_L / 2, y0), (tx - TAB_L / 2, y0 - depth), (tx + TAB_L / 2, y0 - depth), (tx + TAB_L / 2, y0)]
    pts += [(x1, y0), (x1, y1)]
    for tx in sorted(tabs_y1, reverse=True):
        pts += [(tx + TAB_L / 2, y1), (tx + TAB_L / 2, y1 + depth), (tx - TAB_L / 2, y1 + depth), (tx - TAB_L / 2, y1)]
    pts += [(x0, y1)]
    return [('line', pts[i], pts[(i + 1) % len(pts)]) for i in range(len(pts))]


def cap(link, x, y_face, r=0.020, h=0.012, t=0.0012):
    """Hub cap over a pitch joint's sleeve: a thin closed cup - a tube and its end disc."""
    tube = Gm.cylinder(link, 'cap', (x, y_face, Z_SH), (x, y_face - h + t, Z_SH), r) + ([circle_outline(r - t)],)
    end = Gm.cylinder(link, 'cap', (x, y_face - h + t, Z_SH), (x, y_face - h, Z_SH), r)
    return [tube, end]


def stations():
    """x of the distal stations along the arm at the zero pose (m)."""
    x5 = W - 0.078                                  # J5 output face
    x_cp = x5 - J5M['L'] - T_PL                     # forearm end plate, J5 back-mounted on its far face
    if NO_J5:                                       # one end plate: forearm plates on one face, J6 holders on the other
        x5 = x_cp = W - R_LOBE6W - 0.012
    x_ep = W + R_LOBE6W + (0.010 if V10 else 0.028)   # wrist end plate, J7 back-mounted on its far face (v10.4: 18 mm closer)
    if NO_J6:
        x5 = x_cp = x_ep = W
    if KIT and not NO_J5 and not NO_J6:   # kit: J5's output flange 12 mm (a neck) short of J6's knuckle tube end
        x5 = kit_j6_x1() - 0.012 - KT
        if os.environ.get('ROSE_ARM_J5_AT') == 'mid':   # centred between J4's output knuckle and J6's knuckle
            x5 = (kit_j4o_x0() + kit_j6_x1() + J5M['L']) / 2
        elif os.environ.get('ROSE_ARM_J5_AT', '') not in ('', 'mid'):   # v11: the cartridge centre, m past the elbow
            x5 = UPPER + float(os.environ['ROSE_ARM_J5_AT']) + J5M['L'] / 2
        x_cp = x5 - J5M['L'] - T_PL
    xt = x_ep + T_PL + J7M['L']                     # J7 output face = tool flange
    return dict(x5=x5, x_cp=x_cp, x_ep=x_ep, xt=xt)


def dplate(link, xc, x_end, z, yc, side, r0, h, tabs_z, holes=(), keep=0.0, t=T_PL, hmax=1.0, flange=None):
    """A side plate with a lobe (radius r0) on the joint at x = xc and a flat end at x = x_end, half
    height h, with 10 mm tabs standing T proud of the flat end at tabs_z - they pass through the end
    plate. Centre plane y = side*yc. Holes in the plate's own (s, z), s measured from xc toward x_end."""
    sg = 1.0 if x_end > xc else -1.0
    L = abs(x_end - xc)
    d = math.hypot(L, h)
    ph = math.atan2(h, L) + math.acos(min(1.0, r0 / d))
    tt = (r0 * math.cos(ph), r0 * math.sin(ph))
    if V10 and h < r0:   # v10.2 keyhole: the lobe is a full disc on a straight neck - the plate tapers to the joint, not flares
        tt = (math.sqrt(r0 * r0 - h * h), h)
    tb = (tt[0], -tt[1])
    pts = [(L, -h)]
    for tz in sorted(tabs_z):
        pts += [(L, tz - TAB_L / 2), (L + T_PL, tz - TAB_L / 2), (L + T_PL, tz + TAB_L / 2), (L, tz + TAB_L / 2)]
    pts += [(L, h), tt]
    ol = [('line', pts[i], pts[i + 1]) for i in range(len(pts) - 1)]
    ol += [('arc', tt, tb, (0.0, 0.0), True), ('line', tb, (L, -h))]
    o = (xc, side * (yc + t / 2), z)
    return (link, 'sheet', o, (sg, 0.0, 0.0), (0.0, 0.0, 1.0), ol, (0.0, -side * t, 0.0),
            windows(L, r0, h, keep, 0.0, t, hmax, flange if flange is not None else (FLANGE_D if V10 and link in ('fore', 'yoke', 'wrist') else None)) + list(holes))


def end_plate(link, x, z, ya, yb, hz, tabs_z, holes, hy_extra=0.0):
    """A cross plate normal to x at x .. x+T, slotted for the side plates' tabs at y = +ya and -yb."""
    web = max(1.5 * T_PL, 0.004)
    ey = (T_PL + 0.0002) / 2 + web + 0.0003 + hy_extra
    y0, y1 = -yb - ey, ya + ey
    ol = [('line', (y0, -hz), (y1, -hz)), ('line', (y1, -hz), (y1, hz)), ('line', (y1, hz), (y0, hz)), ('line', (y0, hz), (y0, -hz))]
    slots = [rect(yy, tz, T_PL + 0.0002, SLOT_L) for yy in (ya, -yb) for tz in tabs_z]
    return (link, 'sheet', (x, 0.0, z), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), ol, (T_PL, 0.0, 0.0), list(holes) + slots)


def build():
    P = []
    z = Z_SH
    T = T_PL
    # ---- base: 6 mm foot, the yaw RS04 back-mounted on it, printed cassette collar
    # cable bore under J1: r 40, or inside the motor's back bolt circle with a 4 mm web (2026-12-18: the mini's EL05
    # back pattern, bc 38.5, sat inside the r 40 bore - its J1 bolts had no metal)
    r_bore = min(0.040, J1M['back'][1] / 2 - J1M['back'][2] / 2 - 0.004)
    foot_holes = pattern(0.0, 0.0, J1M['back']) + [circ(0.0, 0.0, r_bore)] + \
        [circ(R_FOOT_BOLTS * math.cos(a), R_FOOT_BOLTS * math.sin(a), 0.0033) for a in (math.pi / 4, 3 * math.pi / 4, 5 * math.pi / 4, 7 * math.pi / 4)]
    if PEDESTAL:
        foot_holes += foot_slots()
    P.append(('base', 'base', (0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0),
              [('arc', (R_FOOT, 0.0), (-R_FOOT, 0.0), (0.0, 0.0), True), ('arc', (-R_FOOT, 0.0), (R_FOOT, 0.0), (0.0, 0.0), True)],
              (0.0, 0.0, T_FOOT), foot_holes))
    zb = T_FOOT
    P += motor_prims('base', J1M, 'z', 0.0, zb)
    zo = zb + J1M['L']
    P.append(Gm.cylinder('base', 'printed', (0, 0, zb), (0, 0, zo - J1M['nose_L'] - 0.002), J1M['d'] / 2 + 0.010)
             + ([circle_outline(J1M['d'] / 2 + 0.008)],))
    # ---- turret: disc on the yaw output, two tower plates tabbed into it, straddling the upper arm
    rd = J1M['d'] / 2 + 0.010
    # lymb-mini: a small yaw motor under a wide (twin) shoulder - the disc grows to carry the tower plates' tabs
    rd = max(rd, math.hypot(SH_CA + T, TAB_L / 2 + 0.012) + 1.5 * T + 0.0005)
    if V10:   # the v10 towers' tabs sit at +-22 mm: keep 1.5 T of rim past their slots' outer corners (2026-12-18: 2.5 mm on the mini)
        rd = max(rd, math.hypot(max(SH_CA, SH_CB) + T + 0.0001, 0.022 + TAB_L / 2) + 1.5 * T + 0.0005)
    ks = rd / 0.070                                 # turret features scale with the disc (1.0 on the full arm)
    tx_max = math.sqrt((rd - 1.5 * T - 0.0005) ** 2 - (SH_CA + T) ** 2) - TAB_L / 2 - 0.001   # slot corners keep a rim web
    tower_tabs_x = (-min(0.040 * ks, tx_max), min(0.040 * ks, tx_max))
    if V10:
        tower_tabs_x = (-0.022, 0.022)            # v10.3: on the keyhole tower's neck
    disc_holes = pattern(0.0, 0.0, J1M['out']) + [circ(0.0, 0.045 * ks, 0.012 * ks), circ(0.0, -0.045 * ks, 0.012 * ks)]
    for side, yc in ((1, SH_CA), (-1, SH_CB)):
        for tx in tower_tabs_x:
            disc_holes.append(rect(tx, side * yc, SLOT_L, T + 0.0002))
    P.append(disc('turret', 'base', zo, 'z', rd, T, disc_holes))
    zt = zo + T
    h_t = z - zt
    for side, yc, cb in ((1, SH_CA, False), (-1, SH_CB, True)):
        ol = tower(R_LOBE_SH, 2 * rd, h_t)
        # tabs down into the disc
        fl, fr = (-rd, -h_t), (rd, -h_t)
        if V10:   # v10.3 keyhole tower: the lobe disc on a straight neck, every edge inside the J2 puck or the turret shell
            zk = -math.sqrt(R_LOBE_SH ** 2 - TOWER_NECK ** 2)
            fl, fr = (-TOWER_NECK, -h_t), (TOWER_NECK, -h_t)
            ol = [None, ('line', fr, (TOWER_NECK, zk)), ('arc', (TOWER_NECK, zk), (-TOWER_NECK, zk), (0.0, 0.0), True), ('line', (-TOWER_NECK, zk), fl)]
            if V11:   # v11: the tower is a r 56 disc inside the upper's r 71 knob (it grabs only J2's output, r 36 bolts) on
                # a neck that narrows to +-14 from 80 mm below the axis: it passes the knob / saddle gap (r 71..76, +-13 deg)
                tn, rt = 0.014, 0.056
                zk = -math.sqrt(rt ** 2 - tn ** 2)
                fl, fr = (-0.038, -h_t), (0.038, -h_t)
                ol = [None, ('line', fr, (tn, -0.080)), ('line', (tn, -0.080), (tn, zk)), ('arc', (tn, zk), (-tn, zk), (0.0, 0.0), True),
                      ('line', (-tn, zk), (-tn, -0.080)), ('line', (-tn, -0.080), fl)]
        tabs = []
        for tx in tower_tabs_x:
            tabs += [(tx - TAB_L / 2, -h_t), (tx - TAB_L / 2, -h_t - T), (tx + TAB_L / 2, -h_t - T), (tx + TAB_L / 2, -h_t)]
        pts = [fl] + tabs + [fr]
        ol = [('line', pts[i], pts[i + 1]) for i in range(len(pts) - 1)] + ol[1:]
        holes = [stadium(-0.030 * ks, 0.030 * ks, 0.016 * ks) if not V10 else stadium(-0.014, 0.014, 0.010)]
        dz = 0.105 * h_t / 0.138425                 # tower window: 105 mm below the axis on the full arm
        if V10:                                     # short turret: centred between the J2 output pattern and the foot
            dz = (h_t + 0.024) / 2
        holes = [[(it[0],) + tuple((pt[0], pt[1] - dz) if isinstance(pt, tuple) else pt for pt in it[1:]) for it in w] for w in holes]
        if V11:   # the +-14 neck has no room for the window
            holes = []
        holes += [circ(0.0, 0.0, 0.009)] if (cb and not TWIN_SH) else pattern(0.0, 0.0, J2M['out'])
        P.append(('turret', 'sheet', (0.0, side * (yc + T / 2), z), (1, 0, 0), (0, 0, 1), ol, (0, -side * T, 0), holes))
    P.append(spacer('turret', 0.0, SH_OUT, J2M['out']))
    if TWIN_SH:
        P.append(spacer('turret', 0.0, -SH_OUT - SPACER_T, J2M['out']))
    else:
        P += cap('turret', 0.0, -SH_CB - T / 2)
    if BONES:
        return P + (pedestal() if PEDESTAL else []) + bones()
    if V10:
        P += (pedestal() if PEDESTAL else []) + upper_v10()
    else:
        P += upper_v9()
    # ---- forearm: parallel plates straddling the elbow, flat ends tabbed through an end plate;
    #      the J5 roll RS02 back-mounts on the end plate's far face, a cartridge like the tool roll
    return P + distal()


def upper_v9():
    P = []
    z = Z_SH
    T = T_PL
    # ---- upper arm: constant width; the same back-mounted RS04 joint at both ends
    h_cv = R_LOBE_EL - 0.012
    xa, xb = R_LOBE_SH + MOTOR_CLEAR, UPPER - R_LOBE_EL - MOTOR_CLEAR
    cover_tabs = (xa + 0.020, xb - 0.020)
    yi = SH_PA - T / 2
    slots = []
    for zc in (h_cv - T / 2, -h_cv + T / 2):
        for tx in cover_tabs:
            slots.append(rect(tx, zc, SLOT_L, T + 0.0002))
    nose_bore = J2M['nose_d'] / 2 + 0.002
    nose_bore4 = J4M['nose_d'] / 2 + 0.002
    back_keep = J2M['back'][1] / 2 + J2M['back'][2]
    back_keep4 = J4M['back'][1] / 2 + J4M['back'][2]
    A_holes = [circ(0.0, 0.0, nose_bore), circ(UPPER, 0.0, nose_bore4)] + slots
    B_holes = [circ(0.0, 0.0, bhole(J2M)), circ(UPPER, 0.0, bhole(J4M))] + pattern(0.0, 0.0, J2M['back']) + pattern(UPPER, 0.0, J4M['back']) + slots
    P.append(plate('upper', 'sheet', 0.0, UPPER, z, SH_PA, EL_PA, R_LOBE_SH, R_LOBE_EL, 1, keep0=nose_bore, keep1=nose_bore4, holes=A_holes, hmax=h_cv - T - 0.0062))
    P.append(plate('upper', 'sheet', 0.0, UPPER, z, SH_PB, EL_PB, R_LOBE_SH, R_LOBE_EL, -1, t=T_PB, keep0=back_keep, keep1=back_keep4, holes=B_holes, hmax=h_cv - T - 0.0062))
    for zs in (1, -1):
        zc = z + zs * h_cv - (T if zs > 0 else 0.0)
        ol = tabbed_rect(xa, xb, -yi, yi, cover_tabs, cover_tabs, T)
        P.append(('upper', 'cover', (0.0, 0.0, zc), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), ol, (0.0, 0.0, T)))
    P += motor_prims('upper', J2M, 'y', 0.0, SH_BACK)
    if TWIN_SH:   # second motor mirrored, and the centre web both backs bolt to (tabbed into the covers)
        P += motor_prims('upper', J2M, 'y', 0.0, -SH_BACK, sign=-1)
        P.append(disc('upper', 'sheet', -T / 2, 'y', R_LOBE_SH - 0.004, T,
                      pattern(0.0, 0.0, J2M['back']) + [circ(0.0, 0.0, 0.012)]))
    P += motor_prims('upper', J4M, 'y', UPPER, EL_BACK)
    return P


def upper_v10():
    """v10 upper arm, two links. 'upper': the J2 holder plates (A round the nose, B on the back face)
    run out to an end plate at X3_CP; the J3 roll RS02 back-mounts on its far face, a cartridge on
    the arm axis. 'upperd': a bridge on the J3 output, the J4 elbow holder plates tabbed through it,
    and two tabbed covers between them for torsion."""
    P = []
    z, T = Z_SH, T_PL
    nose_bore = J2M['nose_d'] / 2 + 0.002
    back_keep = J2M['back'][1] / 2 + J2M['back'][2]
    P.append(dplate('upper', 0.0, X3_CP, z, SH_PA, 1, R_LOBE_SH, H_UP, TABS_UP, [circ(0.0, 0.0, nose_bore)], keep=nose_bore))
    P.append(dplate('upper', 0.0, X3_CP, z, SH_PB, -1, R_LOBE_SH, H_UP, TABS_UP,
                    [circ(0.0, 0.0, bhole(J2M))] + pattern(0.0, 0.0, J2M['back']), keep=back_keep))
    P.append(end_plate('upper', X3_CP, z, SH_PA, SH_PB, H_UP, TABS_UP, pattern(0.0, 0.0, J3M['back'], math.pi / 4) + [circ(0.0, 0.0, 0.018)]))
    P += motor_prims('upper', J2M, 'y', 0.0, SH_BACK)
    if TWIN_SH:   # the second J2, mirrored (it was never drawn, so its mass was missing from the totals; holds unchanged, it sits on the axis)
        P += motor_prims('upper', J2M, 'y', 0.0, -SH_BACK, sign=-1)
    P += motor_prims('upper', J3M, 'x', 0.0, X3_CP + T)
    # distal: bridge on the J3 output, then the elbow holder
    P.append(end_plate('upperd', X3_OUT, z, EL_PA, EL_PB, H_UD, TABS_UD, pattern(0.0, 0.0, J3M['out'], math.pi / 6)))
    nose4 = J4M['nose_d'] / 2 + 0.002
    keep4 = J4M['back'][1] / 2 + J4M['back'][2]
    xa, xb = X3_OUT + T + MOTOR_CLEAR, UPPER - R_LOBE_EL - MOTOR_CLEAR
    cover_tabs = (xa + 0.012, xb - 0.012)
    slots = [rect(UPPER - tx, zc, SLOT_L, T + 0.0002) for zc in (H_UDCV - T / 2, -H_UDCV + T / 2) for tx in cover_tabs]
    hm = H_UDCV - T - 0.0062
    P.append(dplate('upperd', UPPER, X3_OUT + T, z, EL_PA, 1, R_LOBE_EL, H_UD, TABS_UD, [circ(0.0, 0.0, nose4)] + slots, keep=nose4, hmax=hm))
    P.append(dplate('upperd', UPPER, X3_OUT + T, z, EL_PB, -1, R_LOBE_EL, H_UD, TABS_UD,
                    [circ(0.0, 0.0, bhole(J4M))] + pattern(0.0, 0.0, J4M['back']) + slots, keep=keep4, hmax=hm))
    yi = EL_PA - T / 2
    for zs in (1, -1):
        zc = z + zs * H_UDCV - (T if zs > 0 else 0.0)
        ol = tabbed_rect(xa, xb, -yi, yi, cover_tabs, cover_tabs, T)
        P.append(('upperd', 'cover', (0.0, 0.0, zc), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), ol, (0.0, 0.0, T)))
    P += motor_prims('upperd', J4M, 'y', UPPER, EL_BACK)
    return P


PED_RB = 0.094   # the desk pedestal's round base plate (v10.2); the desk puck's skin clears it (skin_v10)


def pedestal():
    """Desk pedestal under the foot (v10): a square tube of four 3 mm plates, tabbed up through the
    1/4" foot and down through a 3 mm base plate that bolts to the table. Fixed - part of 'base'.
    Left off when the arm mounts to a body (skip=('base',) drops it with the foot)."""
    P = []
    T, H, S = T_PL, PED_H - T_PL, PED_S
    tabs = (-S / 4, S / 4)
    top, bot = -0.0, -H                      # plate body between the base plate (top face at -H) and the foot (z = 0)
    def side_plate(nx, ny, w):
        # outline in (s along the face, z): tabs T_FOOT up into the foot, T down into the base plate
        pts = [(-w / 2, bot)]
        for tx in tabs:
            pts += [(tx - TAB_L / 2, bot), (tx - TAB_L / 2, bot - T), (tx + TAB_L / 2, bot - T), (tx + TAB_L / 2, bot)]
        pts += [(w / 2, bot), (w / 2, top)]
        for tx in sorted(tabs, reverse=True):
            pts += [(tx + TAB_L / 2, top), (tx + TAB_L / 2, top + T_FOOT), (tx - TAB_L / 2, top + T_FOOT), (tx - TAB_L / 2, top)]
        pts += [(-w / 2, top)]
        ol = [('line', pts[i], pts[(i + 1) % len(pts)]) for i in range(len(pts))]
        win = stadium(-w / 2 + 0.022, w / 2 - 0.022, H / 2 - 0.014)
        holes = [[(it[0],) + tuple((pt[0], pt[1] - H / 2) if isinstance(pt, tuple) else pt for pt in it[1:]) for it in win]] if win else []
        c = S / 2 - T / 2
        if nx:
            return ('base', 'sheet', (nx * c - T / 2, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), ol, (T, 0.0, 0.0), holes)
        return ('base', 'sheet', (0.0, ny * c - T / 2, 0.0), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0), ol, (0.0, T, 0.0), holes)
    for s_ in (1, -1):
        # v10.4: the tube's corners are open - each wall 110 wide on the 130 square, so nothing reaches past
        # r 85 about J1 (rose's torso corner clears r 88 for |y| 87..134); the foot and base plate close the box
        P.append(side_plate(s_, 0, PED_WALL))
        P.append(side_plate(0, s_, PED_WALL))
    # base plate: the foot's outline, table bolts outside the tube, slots for the tabs, cable hole
    c = S / 2 - T / 2
    slots = [rect(sx * c, tx, T + 0.0002, SLOT_L) for sx in (1, -1) for tx in tabs] + \
            [rect(tx, sy * c, SLOT_L, T + 0.0002) for sy in (1, -1) for tx in tabs]
    bolts = [circ(0.084 * math.cos(a), 0.084 * math.sin(a), 0.0033) for a in (0.0, math.pi / 2, math.pi, 3 * math.pi / 2)]
    Rb = PED_RB                                  # v10.2: round, inside the desk puck
    P.append(('base', 'base', (0.0, 0.0, -H - T), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0),
              [('arc', (Rb, 0.0), (-Rb, 0.0), (0.0, 0.0), True), ('arc', (-Rb, 0.0), (Rb, 0.0), (0.0, 0.0), True)],
              (0.0, 0.0, T), slots + bolts + [circ(0.0, 0.0, 0.040)]))
    return P


def foot_slots():
    """Slots in the 1/4" foot for the pedestal tabs (v10)."""
    c = PED_S / 2 - T_PL / 2
    tabs = (-PED_S / 4, PED_S / 4)
    return [rect(sx * c, tx, T_PL + 0.0002, SLOT_L) for sx in (1, -1) for tx in tabs] + \
           [rect(tx, sy * c, SLOT_L, T_PL + 0.0002) for sy in (1, -1) for tx in tabs]


def distal():
    """Forearm, yoke, wrist and tool (shared by v9 and v10)."""
    P = []
    z, T = Z_SH, T_PL
    S = stations()
    x5, x_cp, x_ep, xt = S['x5'], S['x_cp'], S['x_ep'], S['xt']
    h_f, tabs_f = (0.026, (-0.012, 0.012)) if NO_J5 else (0.036, (-0.020, 0.020))   # no J5 cartridge: only the J6 holders to carry
    for side, yc, bush in ((1, EL_CA, False), (-1, EL_CB, True)):
        holes = [circ(0.0, 0.0, 0.009)] if bush else pattern(0.0, 0.0, J4M['out'])
        P.append(dplate('fore', UPPER, x_cp, z, yc, side, R_LOBE_EL, h_f, tabs_f, holes, keep=0.030))
    if NO_J5:
        P.append(end_plate('fore', x_cp, z, EL_CA, EL_CB, h_f, tabs_f, [circ(0.0, 0.0, 0.012)]
                           + [rect(yy, tz, T_PL + 0.0002, SLOT_L) for yy in (WR_PA, -WR_PB) for tz in (-0.010, 0.010)]))
    else:
        P.append(end_plate('fore', x_cp, z, EL_CA, EL_CB, h_f, tabs_f, pattern(0.0, 0.0, J5M['back'], math.pi / 4) + [circ(0.0, 0.0, 0.018)]))
        P += motor_prims('fore', J5M, 'x', 0.0, x_cp + T)
    P.append(spacer('fore', UPPER, EL_OUT, J4M['out'], None if EL_SPACER_T == SPACER_T else EL_SPACER_T))
    P += cap('fore', UPPER, -EL_CB - T / 2)
    # ---- yoke: a bridge on the J5 output; two holder plates for J6 tab through it
    h_y, tabs_y = 0.022, (-0.010, 0.010)
    nose6 = nose_bore(J6M)
    keep6b = J6M['back'][1] / 2 + J6M['back'][2]
    if not NO_J5:
        P.append(end_plate('yoke', x5, z, WR_PA, WR_PB, 0.0205, tabs_y, pattern(0.0, 0.0, J5M['out'], math.pi / 6)))
    P.append(dplate('yoke', W, x5 + T, z, WR_PA, 1, R_LOBE6W, h_y, tabs_y, [circ(0.0, 0.0, nose6)], keep=nose6))
    P.append(dplate('yoke', W, x5 + T, z, WR_PB, -1, R_LOBE6W, h_y, tabs_y,
                    [circ(0.0, 0.0, min(0.018, bhole(J6M)))] + pattern(0.0, 0.0, J6M['back']), keep=keep6b))
    P += motor_prims('yoke', J6M, 'y', W, WR_BACK)
    # ---- wrist: straddles J6; flat ends tabbed through the end plate that carries the J7 cartridge
    h_w, tabs_w = 0.026, (-0.010, 0.010)
    for side, yc, bush in ((1, WR_CA, False), (-1, WR_CB, True)):
        holes = [circ(0.0, 0.0, 0.006)] if bush else pattern(0.0, 0.0, J6M['out'])
        P.append(dplate('wrist', W, x_ep, z, yc, side, R_LOBE6W, h_w, tabs_w, holes, keep=0.018))
    P.append(end_plate('wrist', x_ep, z, WR_CA, WR_CB, h_w, tabs_w, pattern(0.0, 0.0, J7M['back'], math.pi / 4) + [circ(0.0, 0.0, 0.010)]))
    P += motor_prims('wrist', J7M, 'x', 0.0, x_ep + T)
    P.append(spacer('wrist', W, WR_OUT, J6M['out']))
    P += cap('wrist', W, -WR_CB - T / 2, r=0.016, h=0.010)
    # ---- tool: flange on the J7 output, the gripper motor across it, two tapered jaws
    P.append(disc('tool', 'sheet', xt, 'x', J7M['d'] / 2 + 0.002, T, pattern(0.0, 0.0, J7M['out'], 0.0)))
    if NUB:   # the arm ships with a nub (tool-changer face) on J7: an aluminium disc, NUB_L long; gryp is sold apart
        P.append(Gm.cylinder('tool', 'nub', (xt + T, 0, z), (xt + T + NUB_L, 0, z), J7M['d'] / 2 + 0.002))   # solid 6061 disc
        return P
    P.append(cyl('tool', 'actuator', (xt + T + EDU['d'] / 2, -EDU['L'] / 2, z), (xt + T + EDU['d'] / 2, EDU['L'] / 2, z), EDU['d'] / 2))
    for dy in (-0.010, 0.010):
        jaw = [('line', (0.0, -0.016), (JAW, -0.006)), ('line', (JAW, -0.006), (JAW, 0.006)),
               ('line', (JAW, 0.006), (0.0, 0.016)), ('line', (0.0, 0.016), (0.0, -0.016))]
        P.append(('tool', 'sheet', (xt + T + EDU['d'], dy - T / 2, z), (1, 0, 0), (0, 0, 1), jaw, (0, T, 0)))
    return P


# ---------------------------------------------------------------- bones (ROSE_ARM_FRAME=bones)
SCS_TUBE = {'25': (0.0254, 0.0016), '38': (0.0381, 0.00165), '51': (0.0508, 0.00318)}   # SendCutSend round 6061: OD, wall
TK = 0.005             # knuckle face plate (billet, on a motor face)
TW = 0.005             # knuckle wall beyond the can
SOCK_L, SOCK_W = 0.0225, 0.0025   # tube socket depth and wall (22.5 mm: the J3 output knuckle, flange + socket, makes SCS CNC's 1" minimum)
CLR = 0.004            # can to wall


BONE_PARTS = []      # [(part name, process, [prims])], filled by bones(): what gets made, for fab_bones.py


def part(name, proc, prims):
    BONE_PARTS.append((name, proc, list(prims)))
    return list(prims)


def bones_tubes():
    """(upper, forearm) SCS tube keys. The upper tube carries J4's torque and, tip blocked, J2's; see V10.9.md."""
    if KIT:   # kit: one tube for the line, but the twin's upper arm keeps 51 (38 sees 145 MPa at twin RS04 peak, tip blocked)
        return ('51', '38') if (J2M is RS04 and TWIN_SH) else ('38', '38')
    if J2M is RS04:
        return ('51', '38') if TWIN_SH else ('38', '38')
    return ('38', '25')


def ring(link, mat, a, b, r_out, r_in):
    return Gm.cylinder(link, mat, a, b, r_out) + ([circle_outline(r_in)],)


def tube_seg(link, key, x0, x1):
    D, t = SCS_TUBE[key]
    return ring(link, 'tube', (x0, 0.0, Z_SH), (x1, 0.0, Z_SH), D / 2, D / 2 - t)


def knuckle_pitch(link, m, xj, y0, y1, holes, sx, key):
    """A pitch-joint knuckle: a face plate (y0..y1, normal y) on the motor's back or output face, a wall
    beyond the can toward sx (+1/-1 along x) that turns to the arm axis, and a tube socket on the axis.
    Returns (prims, x of the socket's open end)."""
    D = SCS_TUBE[key][0]
    rs = D / 2 + SOCK_W
    r = m['d'] / 2 + 0.002
    xw0 = xj + sx * (m['d'] / 2 + CLR)
    xw1 = xw0 + sx * TW
    ya, yb = min(y0, y1), max(y0, y1)
    # face plate: the lobe on the joint and a neck out to the wall, half height rs
    tt = (math.sqrt(r * r - rs * rs), rs)
    L = abs(xw1 - xj)
    ol = [('line', (L, -rs), (L, rs)), ('line', (L, rs), tt), ('arc', tt, (tt[0], -tt[1]), (0.0, 0.0), True), ('line', (tt[0], -tt[1]), (L, -rs))]
    P = [(link, 'knuckle', (xj, ya, Z_SH), (sx, 0.0, 0.0), (0.0, 0.0, 1.0), ol, (0.0, yb - ya, 0.0), list(holes))]
    # wall: from the face plate across to the far side of the axis
    wa, wb = (-rs, yb) if ya > 0 else (ya, rs)
    ol = [('line', (wa, -rs), (wb, -rs)), ('line', (wb, -rs), (wb, rs)), ('line', (wb, rs), (wa, rs)), ('line', (wa, rs), (wa, -rs))]
    P.append((link, 'knuckle', (min(xw0, xw1), 0.0, Z_SH), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), ol, (TW, 0.0, 0.0), [circ(0.0, 0.0, D / 2 - 0.004)]))
    xs = xw1 + sx * SOCK_L
    P.append(ring(link, 'knuckle', (xw1, 0.0, Z_SH), (xs, 0.0, Z_SH), rs, D / 2))
    return P, xw1


def knuckle_roll(link, m, x, pat, sx, key, ang=0.0, socket=True):
    """A roll-joint knuckle: a flange normal to x at x..x+T on the motor's back or output pattern, and a
    tube socket toward sx. Returns (prims, x of the socket's floor)."""
    D = SCS_TUBE[key][0]
    rs = D / 2 + SOCK_W
    P = [disc(link, 'knuckle', x, 'x', max(m['d'] / 2 + 0.002, rs), T_PL, pattern(0.0, 0.0, pat, ang) + [circ(0.0, 0.0, min(0.010, D / 2 - 0.004, pat[1] / 2 - pat[2] / 2 - 0.0015))])]   # cable hole, a 1.5 mm web inside the bolt holes
    P[0] = (link, 'knuckle') + P[0][2:]
    xf = x + T_PL if sx > 0 else x
    if socket:
        P.append(ring(link, 'knuckle', (xf, 0.0, Z_SH), (xf + sx * SOCK_L, 0.0, Z_SH), rs, D / 2))
    return P, xf


KT = float(os.environ.get("ROSE_ARM_KIT_T", "0.00483"))   # kit: every knuckle plate is 3/16" (.190") 6061, laser-cut (0.00635: 1/4")
KP = 'laser %s 6061' % ('3/16' if KT < 0.0055 else '1/4')
TONGUE_L = 0.030    # kit: the tongue's run inside the tube (2 x M4 cross-bolts at 8 and 22 mm)


KIT_TAB = 0.010     # kit: the tongue's tabs through slots in the tube's end, 10 mm deep
KIT_BOLT = (0.007, 0.022)   # kit: 2 x M4 cross-bolts through tube and tongue, from the tube's end (the first inside the 10 mm tab, clear of its step)


def neck_screw_z(D, t):
    """z of a neck's T-nut screw (below the axis, clear of the wall's cable hole above it)."""
    return (D / 2 - t) - 0.0046


def kit_tongue(link, xw, sx, D, t, L=TONGUE_L, neck=False, screws=(False, False)):
    """The tongue: a KT plate on the arm axis (normal y) from a wall face at xw toward sx, as tall as the tube's
    bore. A tab (half height) goes back through the wall's slot; two tabs out to the tube's OD key into slots in
    the tube's end (clocking, no jig); 2 x M4 cross-bolts. neck: wall tabs at both ends, no tube."""
    h, R_, hw = D / 2 - t, D / 2, (D / 2 - t) / 2
    if neck:
        # 2026-12-18: a T-nut slot at each pitch-wall end (screws=(start, end)): an M4x16 button head through the wall,
        # its head in the 4 mm can gap, into an M4 square nut (DIN 562, 7 x 2.2) in the plate - pulls the neck's shoulder
        # tight to the wall. A roll-flange end needs none: its tab is trapped between the flange's slot and the motor face.
        zs, s, n, na, nb, c = neck_screw_z(D, t), 0.00215, 0.0036, 0.005, 0.0074, 0.012
        def tslot(x, d):   # from the edge at x, into the plate along d (+1 / -1), walking up in z from -zs-s to -zs+s
            q = [(0, -s), (na, -s), (na, -n), (nb, -n), (nb, -s), (c, -s), (c, s), (nb, s), (nb, n), (na, n), (na, s), (0, s)]
            return [(x + d * u, -zs + v) for u, v in q]
        st = tslot(0, 1)[::-1] if screws[0] else []
        en = tslot(L, -1) if screws[1] else []
        pts = [(-KT, -hw), (0, -hw)] + st + [(0, -h), (L, -h)] + en + [(L, -hw), (L + KT, -hw), (L + KT, hw), (L, hw), (L, h), (0, h), (0, hw), (-KT, hw)]
        holes = []
    else:
        pts = [(-KT, -hw), (0, -hw), (0, -R_), (KIT_TAB, -R_), (KIT_TAB, -h), (L, -h), (L, h), (KIT_TAB, h), (KIT_TAB, R_), (0, R_), (0, hw), (-KT, hw)]
        holes = [s_ for s_ in KIT_BOLT if s_ < L - 0.003]
    x0 = min(xw, xw + sx * L)
    m = lambda s_: s_ if sx > 0 else L - s_
    q = [(m(a), b) for a, b in pts]
    ol = [('line', q[i], q[(i + 1) % len(q)]) for i in range(len(q))]
    return (link, 'kitplate', (x0, -KT / 2, Z_SH), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0), ol, (0.0, KT, 0.0), [circ(m(s_), 0.0, 0.00225) for s_ in holes])


def kit_slot_hole(D, t):
    """The tongue's slot in a wall or flange sketch (u along y, v along z), 0.1 mm clear."""
    a, b = KT / 2 + 0.0001, (D / 2 - t) / 4 + 0.0001
    return [('line', (-a, -b), (a, -b)), ('line', (a, -b), (a, b)), ('line', (a, b), (-a, b)), ('line', (-a, b), (-a, -b))]


def _hole_circles(holes):
    """(cs, cz, r) of every round hole in a sketch's hole list (circ() items); slots are skipped."""
    out = []
    for it in holes:
        if it and it[0][0] == 'arc':
            (_, st, _e, c, _ccw) = it[0]
            out.append((c[0], c[1], math.hypot(st[0] - c[0], st[1] - c[1])))
    return out


def _pick_tabs(h, forbid, tab=0.008, edge=0.001, gap=0.0015):
    """Two tabs on a plate end of half-height h: the longest free run on each side of v = 0, avoiding forbid
    [(v0, v1)] by gap; each tab at most `tab` long, centred in its run. Returns [(v0, v1), (v0, v1)]."""
    bad = sorted((a - gap, b + gap) for a, b in forbid)
    def free(lo, hi):
        runs, x = [], lo
        for a, b in bad:
            if b <= x or a >= hi:
                continue
            if a > x:
                runs.append((x, a))
            x = max(x, b)
        if x < hi:
            runs.append((x, hi))
        return max(runs, key=lambda r: r[1] - r[0])
    tabs = []
    for lo, hi in ((-h + edge, 0.0), (0.0, h - edge)):
        a, b = free(lo, hi)
        L = min(tab, b - a)
        assert L >= 0.004, ('face tab run too short', a, b)
        c = (a + b) / 2
        tabs.append((c - L / 2, c + L / 2))
    return tabs


CORNER = []   # (link, vs or None): where each face-to-wall T-nut went, for the docs / fab flags


def kit_pitch(link, m, xj, yface, side, holes, sx, key, web=None):
    """A pitch-joint kit knuckle: a face plate (KT thick, on the motor face at yface, growing away from the
    motor: side = -1 toward -y; web=T: instead a T-thick centre web on y = 0 between twin motors), a wall plate
    (KT, normal x) beyond the can that spans to the far side of the axis, and a tongue on the axis into the tube.
    Returns ([face, wall, tongue], x where the tube starts).
    2026-12-18 corner joint (Cam: "Yes, design it"): the face stops at the wall's inner face and goes through it
    on two tabs (slots in the wall, 0.1 mm clear); an M4x16 button head from the wall's outer face into a DIN 562
    square nut in a T-slot in the face's edge pulls them together. The screw sits clear of the tube (head r 3.8
    + 0.5 mm), the motor's bolt holes and the tabs. A 1/8" web is too thin for an in-plane M4: tabs only (the web is
    clamped between the twin backs, and the wall is held by the neck's own T-nut)."""
    D, t = SCS_TUBE[key]
    h = D / 2 + 0.003
    r = m['d'] / 2 + 0.002
    if web:
        ya, yb = -web / 2, web / 2
    else:
        ya, yb = sorted((yface, yface + side * KT))
    yc = (ya + yb) / 2
    xw0 = xj + sx * (m['d'] / 2 + CLR)
    xw1 = xw0 + sx * KT
    tt = (math.sqrt(r * r - h * h), h)
    Lw, L = abs(xw0 - xj), abs(xw1 - xj)
    s_, n_, na, nb, c_ = 0.00215, 0.0036, 0.005, 0.0074, 0.012     # the neck's T-slot: screw half-width, nut half-width, nut from/to, depth
    vs = None
    if not web:
        hc = _hole_circles(holes)
        def ok(v):
            if abs(v) + n_ > h - 0.001:
                return False
            if math.hypot(yc, v) - 0.0038 < D / 2 + 0.0005:      # the screw head on the wall's outer face vs the tube
                return False
            for cs, cz, rr in hc:                                  # the slot's box [Lw - c, Lw] x [v - n, v + n] vs each hole
                dx = max(Lw - c_ - cs, 0.0, cs - Lw)
                dz = max(v - n_ - cz, 0.0, cz - v - n_)
                if math.hypot(dx, dz) < rr + 0.001:
                    return False
            return True
        for k in range(0, int(h * 2000)):
            for v in ((k * 0.0005, -k * 0.0005) if k else (0.0,)):
                if ok(v):
                    vs = v
                    break
            if vs is not None:
                break
        forbid = [(vs - 0.005, vs + 0.005)] if vs is not None else []   # the wall's ear (+-5 mm) and the nut pocket (+-3.6)
    else:   # the web shares u = 0 with the tongue's slot, the cable hole and the neck's screw hole in the wall
        hw = (D / 2 - t) / 2
        zs = neck_screw_z(D, t)
        forbid = [(-hw / 2, hw / 2), (0.0105 - 0.004, 0.0105 + 0.004), (-zs - 0.00225, -zs + 0.00225)]
    CORNER.append((link, vs))
    if web:   # 2026-12-18: the web's tabs are open notches at the wall's top and bottom edges, 3 mm clear of its holes
        top = max(f[1] for f in forbid if f[0] > 0) + 0.003
        bot = min(f[0] for f in forbid if f[1] < 0) - 0.003
        tabs = [(-h, min(bot, -h + 0.008)), (max(top, h - 0.008), h)]
        assert tabs[0][1] - tabs[0][0] >= 0.0039 and tabs[1][1] - tabs[1][0] >= 0.0039, ('web tabs too short', tabs)
    else:
        tabs = _pick_tabs(h, forbid)
    # face outline, in (u along sx from the joint, v = z): up the wall end with the tabs (and the T-slot), back over the lobe
    end = []
    for a_, b_ in tabs:
        end.append(('tab', a_, b_))
    if vs is not None:
        end.append(('slot', vs - s_, vs + s_))
    pts = [(Lw, -h)] if not web else [(L, -h), (L, tabs[0][1]), (Lw, tabs[0][1]), (Lw, tabs[1][0]), (L, tabs[1][0]), (L, h)]
    for kind, a_, b_ in ([] if web else sorted(end, key=lambda e: e[1])):
        if kind == 'tab':
            pts += [(Lw, a_), (L, a_), (L, b_), (Lw, b_)]
        else:
            v0 = vs
            pts += [(Lw, v0 - s_), (Lw - na, v0 - s_), (Lw - na, v0 - n_), (Lw - nb, v0 - n_), (Lw - nb, v0 - s_), (Lw - c_, v0 - s_),
                    (Lw - c_, v0 + s_), (Lw - nb, v0 + s_), (Lw - nb, v0 + n_), (Lw - na, v0 + n_), (Lw - na, v0 + s_), (Lw, v0 + s_)]
    if not web:
        pts += [(Lw, h)]
    ol = [('line', pts[i], pts[i + 1]) for i in range(len(pts) - 1)]
    ol += [('line', pts[-1], tt), ('arc', tt, (tt[0], -tt[1]), (0.0, 0.0), True), ('line', (tt[0], -tt[1]), pts[0])]
    face = (link, 'kitplate', (xj, ya, Z_SH), (sx, 0.0, 0.0), (0.0, 0.0, 1.0), ol, (0.0, yb - ya, 0.0), list(holes))
    wh = [kit_slot_hole(D, t), circ(0.0, 0.0105, 0.004)]
    if web:   # the web sits mid-wall: the wall spans both sides of it, notched top and bottom for the web's tabs
        wa, wb, g = -h, h, 0.0001
        n0, n1 = ya - g, yb + g
        pe = [(wa, -h), (n0, -h), (n0, tabs[0][1] + g), (n1, tabs[0][1] + g), (n1, -h), (wb, -h),
              (wb, h), (n1, h), (n1, tabs[1][0] - g), (n0, tabs[1][0] - g), (n0, h), (wa, h)]
        wol = [('line', pe[i], pe[(i + 1) % len(pe)]) for i in range(len(pe))]
    else:     # the face is flush with the wall's edge: the tabs sit in notches open to that edge (a finger joint), so the wall keeps its size
        g = 0.0001
        wa, wb = (-h, yb) if ya > 0 else (ya, h)
        e = wb if ya > 0 else wa                 # the edge the face is flush with
        inner = (ya - g) if ya > 0 else (yb + g)  # how deep the notch goes
        # the screw's hole is on the face's mid-plane, 2.4 mm in from that edge: an ear 4 mm proud of the edge, +-5 mm
        # about the screw, keeps 4 mm of wall round the hole (the rest of the edge stays put, for the skin)
        EAR, EW = 0.004, 0.005
        feats = [('n', a_, b_) for a_, b_ in tabs] + ([('e', vs - EW, vs + EW)] if vs is not None else [])
        if ya > 0:   # walk: bottom edge -> up the face edge (u = wb) with notches / ear -> top -> down the far edge
            pe = [(wb, -h)]
            for k, a_, b_ in sorted(feats, key=lambda f: f[1]):
                if k == 'n':
                    pe += [(wb, a_ - g), (inner, a_ - g), (inner, b_ + g), (wb, b_ + g)]
                else:
                    pe += [(wb, a_), (wb + EAR, a_), (wb + EAR, b_), (wb, b_)]
            pe += [(wb, h), (wa, h), (wa, -h)]
        else:        # face edge is u = wa: walk down it
            pe = [(wa, h)]
            for k, a_, b_ in sorted(feats, key=lambda f: -f[2]):
                if k == 'n':
                    pe += [(wa, b_ + g), (inner, b_ + g), (inner, a_ - g), (wa, a_ - g)]
                else:
                    pe += [(wa, b_), (wa - EAR, b_), (wa - EAR, a_), (wa, a_)]
            pe += [(wa, -h), (wb, -h), (wb, h)]
        wol = [('line', pe[i], pe[(i + 1) % len(pe)]) for i in range(len(pe))]
    if vs is not None:
        wh.append(circ(yc, vs, 0.00225))
    wall = (link, 'kitplate', (min(xw0, xw1), 0.0, Z_SH), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), wol, (KT, 0.0, 0.0), wh)
    return [face, wall, kit_tongue(link, xw1, sx, D, t)], xw1


def kit_roll(link, m, x, pat, sx, key, ang=0.0, tongue=True):
    """A roll-joint kit knuckle: a KT flange normal to x on the motor's pattern, at x (toward sx), and a tongue
    into the tube. Returns ([flange(, tongue)], x where the tube starts)."""
    D, t = SCS_TUBE[key]
    x0 = x if sx > 0 else x - KT
    rf = max(m['d'] / 2 + 0.002, D / 2 + 0.003)
    if V11:   # v11: the flange only as big as its bolt circle needs (3 mm past the holes), inside the T2 shell
        rf = max(pat[1] / 2 + pat[2] / 2 + 0.003, D / 2 + 0.003)
    f = disc(link, 'kitplate', x0, 'x', rf, KT, pattern(0.0, 0.0, pat, ang) + [kit_slot_hole(D, t)])
    xf = x0 + KT if sx > 0 else x0
    return ([f, kit_tongue(link, xf, sx, D, t)] if tongue else [f]), xf


def is_neck(a, b):
    return abs(b - a) < 2 * TONGUE_L + 0.010


def neck_wall(kp, a, b, key):
    """Give a kit_pitch wall the neck's T-nut screw hole when the span a..b is a neck."""
    if is_neck(a, b) and abs(b - a) >= 0.014:
        D, t = SCS_TUBE[key]
        w = kp[1]
        kp[1] = w[:7] + (w[7] + [circ(0.0, -neck_screw_z(D, t), 0.00225)],)
    return kp


def kit_span(link, name, a, b, key, ta, tb, screws=(False, False)):
    """The link between two kit knuckles' tube ends a and b: the tube and both tongues (ta, tb); a span too short
    for two tongues becomes one neck plate - a single tongue from wall to wall, no tube."""
    D, t = SCS_TUBE[key]
    if is_neck(a, b):
        return part(name + '-neck', KP, [kit_tongue(link, min(a, b), 1, D, t, L=abs(b - a), neck=True, screws=screws)])
    return (part(name + '-tongue-a', KP, [ta]) + part(name + '-tongue-b', KP, [tb])
            + part(name + '-tube', 'tube', [tube_seg(link, key, a, b)]))


def kit_j6_knuckle(kf):
    """J6's body knuckle on the yoke: ([face, wall, tongue], x where its tube starts)."""
    if J6M.get('front_mount'):   # RS03: the face plate on the lug ring round the pilot (see RS03)
        return kit_pitch('yoke', J6M, W, WR_OUT - J6M['nose_L'], 1, pattern(0.0, 0.0, J6M['front'], math.pi / 8) + [circ(0.0, 0.0, J6M['nose_d'] / 2 + 0.0015)], -1, kf)
    return kit_pitch('yoke', J6M, W, WR_BACK, -1, pattern(0.0, 0.0, J6M['back']) + [circ(0.0, 0.0, min(0.010, bhole(J6M)))], -1, kf)


def kit_j4o_x0():
    """x where J4's output knuckle tube starts (no side effects on CORNER)."""
    n = len(CORNER)
    x0 = kit_pitch('fore', J4M, UPPER, EL_OUT, 1, pattern(0.0, 0.0, J4M['out']) + [circ(0.0, 0.0, 0.006)], 1, bones_tubes()[1])[1]
    del CORNER[n:]
    return x0


def kit_j6_x1():
    """x where J6's knuckle tube starts (no side effects on CORNER)."""
    n = len(CORNER)
    x1 = kit_j6_knuckle(bones_tubes()[1])[1]
    del CORNER[n:]
    return x1


def v11_riser(link, xj, yo, xw, key, pts, r_lobe, holes, z_lo=None):
    """v11 (T2): a parent's pitch knuckle that rises into its cup's back. A wall (normal x, xw..xw+KT) on the link's tube
    and tongue, and a riser plate (KT, normal y, on the child's output face at yo) from the wall up through the cup's back
    and the 3 mm cup gap to a lobe (r_lobe) on the output pattern - it never enters the open crease below the axis.
    pts (mm, about the joint): A, H, G below the lobe's back, D, C, B above it. Returns ([riser, wall, tongue], xw)."""
    D, t = SCS_TUBE[key]
    h = D / 2 + 0.003
    zl = -h if z_lo is None else z_lo
    m_ = lambda p: (p[0] / 1e3, p[1] / 1e3)
    A, H, G, Dp, C, B = (m_(p) for p in pts)
    a0, a1 = math.radians(245), math.radians(115)
    L0, L1 = (r_lobe * math.cos(a0), r_lobe * math.sin(a0)), (r_lobe * math.cos(a1), r_lobe * math.sin(a1))
    q = [A, H, G, L0]
    ol = [('line', q[i], q[i + 1]) for i in range(3)] + [('arc', L0, L1, (0.0, 0.0), True)]
    q = [L1, Dp, C, B, A]
    ol += [('line', q[i], q[i + 1]) for i in range(4)]
    riser = (link, 'kitplate', (xj, yo, Z_SH), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0), ol, (0.0, KT, 0.0), list(holes))
    y1 = yo + KT
    wol = [('line', (-h, zl), (y1, zl)), ('line', (y1, zl), (y1, h)), ('line', (y1, h), (-h, h)), ('line', (-h, h), (-h, zl))]
    wall = (link, 'kitplate', (xw, 0.0, Z_SH), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), wol, (KT, 0.0, 0.0), [kit_slot_hole(D, t), circ(0.0, 0.0105, 0.004)])
    return [riser, wall, kit_tongue(link, xw, -1, D, t)], xw


V11_EL_WALL, V11_WR_WALL = 0.205, 0.443   # v11 riser walls (x): clear of the lifted underside at elbow & wrist


def kit_frame():
    """Upper arm, forearm, wrist and tool as a kit (ROSE_ARM_FRAME=kit)."""
    P = []
    BONE_PARTS.clear()
    CORNER.clear()
    ku, kf = bones_tubes()
    D, tw = SCS_TUBE[ku]
    T = T_PL
    hb = lambda m: [circ(0.0, 0.0, bhole(m))]
    # ---- shoulder: twin - a 1/8" centre web between the J2 backs (as bones), its wall and tongue; single - on J2's back
    kr, xf = kit_roll('upper', J3M, X3_CP + T, J3M['back'], -1, ku, math.pi / 4)
    if TWIN_SH:
        kp, xs = kit_pitch('upper', J2M, 0.0, T / 2, -1, pattern(0.0, 0.0, J2M['back']) + hb(J2M), 1, ku, web=T)
        kp = neck_wall(kp, xs, xf, ku)
        P += part('j2-web', 'laser 1/8 6061', kp[:1]) + part('j2-wall', KP, kp[1:2])
        P += motor_prims('upper', J2M, 'y', 0.0, SH_BACK)
        P += motor_prims('upper', J2M, 'y', 0.0, -SH_BACK, -1)
    else:
        kp, xs = kit_pitch('upper', J2M, 0.0, SH_BACK, -1, pattern(0.0, 0.0, J2M['back']) + hb(J2M), 1, ku)
        kp = neck_wall(kp, xs, xf, ku)
        P += part('j2-face', KP, kp[:1]) + part('j2-wall', KP, kp[1:2])
        P += motor_prims('upper', J2M, 'y', 0.0, SH_BACK)
    P += part('j3-back-flange', KP, kr[:1])
    P += kit_span('upper', 'shoulder', xs, xf, ku, kp[2], kr[1], screws=(True, False))
    P += motor_prims('upper', J3M, 'x', 0.0, X3_CP + T)
    # ---- upper: J3 output flange, tube, J4 body knuckle
    kr, x0 = kit_roll('upperd', J3M, X3_OUT, J3M['out'], 1, ku, math.pi / 6)
    if V11:   # T2: J4's stator in the forearm knob; the upper's riser takes J4's output up through the cup's back
        kp, x1 = v11_riser('upperd', UPPER, EL_OUT, V11_EL_WALL, ku, [(-90.2, -22.05), (-68.0, 10.0), (-47.0, 10.0), (-28.3, 36.2), (-57.7, 36.0), (-90.2, 22.05)],
                           0.021, pattern(0.0, 0.0, J4M['out']) + [circ(0.0, 0.0, 0.006)])
        kp = neck_wall(kp, x0, x1, ku)
        P += part('j3-out-flange', KP, kr[:1])
        P += part('j4-riser', KP, kp[:1]) + part('j4-wall', KP, kp[1:2])
        P += kit_span('upperd', 'upper', x0, x1, ku, kr[1], kp[2], screws=(False, True))
        P += motor_prims('fore', J4M, 'y', UPPER, EL_BACK)
    else:
        kp, x1 = kit_pitch('upperd', J4M, UPPER, EL_BACK, -1, pattern(0.0, 0.0, J4M['back']) + hb(J4M), -1, ku)
        kp = neck_wall(kp, x0, x1, ku)
        P += part('j3-out-flange', KP, kr[:1])
        P += part('j4-face', KP, kp[:1]) + part('j4-wall', KP, kp[1:2])
        P += kit_span('upperd', 'upper', x0, x1, ku, kr[1], kp[2], screws=(False, True))
        P += motor_prims('upperd', J4M, 'y', UPPER, EL_BACK)
    # ---- forearm: J4 output knuckle, tube, J6 body knuckle
    S = stations()
    x_ep, xt = S['x_ep'], S['xt']
    if V11:   # the forearm's knuckle bolts to J4's back (its stator), inside the knob
        k4, x0 = kit_pitch('fore', J4M, UPPER, EL_BACK, -1, pattern(0.0, 0.0, J4M['back']) + hb(J4M), 1, kf)
    else:
        k4, x0 = kit_pitch('fore', J4M, UPPER, EL_OUT, 1, pattern(0.0, 0.0, J4M['out']) + [circ(0.0, 0.0, 0.006)], 1, kf)
    if NO_J6:   # no wrist pitch: the forearm tube runs from J4's output knuckle into J7's back flange (a roll knuckle)
        kr, x1 = kit_roll('wrist', J7M, x_ep + T, J7M['back'], -1, kf, math.pi / 4)
        k4 = neck_wall(k4, x0, x1, kf)
        P += part('j4o-face', KP, k4[:1]) + part('j4o-wall', KP, k4[1:2])
        P += part('j7-back-flange', KP, kr[:1])
        P += kit_span('fore', 'forearm', x0, x1, kf, k4[2], kr[1], screws=(True, False))
        P += motor_prims('wrist', J7M, 'x', 0.0, x_ep + T)
        P += part('tool-disc', 'laser 1/8 5052', [disc('tool', 'sheet', xt, 'x', J7M['d'] / 2 + 0.002, T, pattern(0.0, 0.0, J7M['out'], 0.0))])
        P += part('nub', 'laser 1/2 6061', [Gm.cylinder('tool', 'nub', (xt + T, 0, Z_SH), (xt + T + NUB_L, 0, Z_SH), J7M['d'] / 2 + 0.002)])
        return P
    if V11:   # T2: J6's stator in the wrist knob; the yoke's riser takes J6's output up through the cup's back
        kp, x1 = v11_riser('yoke', W, WR_OUT, V11_WR_WALL, kf, [(-52.2, -10.5), (-47.0, 8.0), (-37.4, 6.6), (-21.2, 30.3), (-41.0, 28.7), (-52.2, 22.05)],
                           0.017, pattern(0.0, 0.0, J6M['out']) + [circ(0.0, 0.0, 0.004)], z_lo=-0.0105)
    else:
        kp, x1 = kit_j6_knuckle(kf)
    if not NO_J5:   # 7 DOF: forearm tube -> J5 back flange | J5 | J5 output flange -> neck -> J6 knuckle (the yoke)
        kb, xb = kit_roll('fore', J5M, S['x_cp'] + T, J5M['back'], -1, kf, math.pi / 4)
        ko, xo = kit_roll('yoke', J5M, S['x5'], J5M['out'], 1, kf, math.pi / 6)
        k4 = neck_wall(k4, x0, xb, kf)
        kp = neck_wall(kp, xo, x1, kf)
        P += part('j4o-face', KP, k4[:1]) + part('j4o-wall', KP, k4[1:2])
        P += part('j5-back-flange', KP, kb[:1]) + part('j5-out-flange', KP, ko[:1])
        P += kit_span('fore', 'forearm', x0, xb, kf, k4[2], kb[1], screws=(True, False))
        P += motor_prims('fore', J5M, 'x', 0.0, S['x_cp'] + T)
        P += part('j6-riser' if V11 else 'j6-face', KP, kp[:1]) + part('j6-wall', KP, kp[1:2])
        P += kit_span('yoke', 'wrist', xo, x1, kf, ko[1], kp[2], screws=(False, abs(x1 - xo) >= 0.014))
    else:
        k4 = neck_wall(k4, x0, x1, kf)
        kp = neck_wall(kp, x0, x1, kf)
        P += part('j4o-face', KP, k4[:1]) + part('j4o-wall', KP, k4[1:2])
        P += part('j6-face', KP, kp[:1]) + part('j6-wall', KP, kp[1:2])
        P += kit_span('fore', 'forearm', x0, x1, kf, k4[2], kp[2], screws=(True, True))
    if V11:   # the wrist: one plate on J6's back (its stator, in the knob) through the waist to J7's round back flange
        xe = x_ep + T - KT
        uE, hE, w_, r6 = (xe + KT - W) * 1e3, 20.0, 17.0, 31.0
        a = math.radians(60)
        L0, L1 = (r6 * math.cos(a) / 1e3, r6 * math.sin(a) / 1e3), (r6 * math.cos(a) / 1e3, -r6 * math.sin(a) / 1e3)
        q = [(uE / 1e3, -hE / 1e3), (uE / 1e3, hE / 1e3), (0.042, w_ / 1e3), L0]
        ol = [('line', q[i], q[i + 1]) for i in range(3)] + [('arc', L0, L1, (0.0, 0.0), True)]
        q = [L1, (0.042, -w_ / 1e3), (uE / 1e3, -hE / 1e3)]
        ol += [('line', q[i], q[i + 1]) for i in range(2)]
        P += part('j6b-plate', KP, [('wrist', 'kitplate', (W, WR_BACK - KT, Z_SH), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0), ol, (0.0, KT, 0.0),
                                     pattern(0.0, 0.0, J6M['back']) + [circ(0.0, 0.0, 0.006)])])
        P += motor_prims('wrist', J6M, 'y', W, WR_BACK)
        P += part('j7-back-flange', KP, [disc('wrist', 'kitplate', xe, 'x', J7M['d'] / 2 + 0.002, KT, pattern(0.0, 0.0, J7M['back'], math.pi / 4) + [circ(0.0, 0.0, 0.006)])])
        P += motor_prims('wrist', J7M, 'x', 0.0, x_ep + T)
        P += part('tool-disc', 'laser 1/8 5052', [disc('tool', 'sheet', xt, 'x', J7M['d'] / 2 + 0.002, T, pattern(0.0, 0.0, J7M['out'], 0.0))])
        if NUB:
            P += part('nub', 'laser 1/2 6061', [Gm.cylinder('tool', 'nub', (xt + T, 0, Z_SH), (xt + T + NUB_L, 0, Z_SH), J7M['d'] / 2 + 0.002)])
        return P
    P += motor_prims('yoke', J6M, 'y', W, WR_BACK)
    # ---- wrist: two plates - a face on J6's output, tabbed into J7's back flange at x_ep
    r6 = J6M['d'] / 2 + 0.002
    h = max(J7M['d'] / 2 + 0.002, 0.012)
    xe = x_ep + T - KT
    L = xe + KT - W
    tt = (math.sqrt(max(r6 * r6 - h * h, 0.0)), min(h, r6))
    ol = [('line', (L, -h), (L, h)), ('line', (L, h), tt), ('arc', tt, (tt[0], -tt[1]), (0.0, 0.0), True), ('line', (tt[0], -tt[1]), (L, -h))]
    P += part('j6o-face', KP, [('wrist', 'kitplate', (W, WR_OUT + WR_SP, Z_SH), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0), ol, (0.0, KT, 0.0), pattern(0.0, 0.0, J6M['out']) + [circ(0.0, 0.0, 0.004)])])
    if WR_SP > 0:   # RS03: the output spacer (inside the pilot's Ø70, so it turns clear of the yoke's plate)
        P += part('j6o-spacer', 'laser 1/4 6061', [disc('wrist', 'kitplate', WR_OUT, 'y', 0.026, WR_SP, pattern(0.0, 0.0, J6M['out']) + [circ(0.0, 0.0, 0.004)], c=(W, 0.0))])
    ya, yb = -h, WR_OUT + WR_SP + KT
    ol = [('line', (ya, -h), (yb, -h)), ('line', (yb, -h), (yb, h)), ('line', (yb, h), (ya, h)), ('line', (ya, h), (ya, -h))]
    P += part('j7-back-flange', KP, [('wrist', 'kitplate', (xe, 0.0, Z_SH), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), ol, (KT, 0.0, 0.0),
                                                 pattern(0.0, 0.0, J7M['back'], math.pi / 4) + [circ(0.0, 0.0, 0.006)])])
    P += motor_prims('wrist', J7M, 'x', 0.0, x_ep + T)
    P += part('tool-disc', 'laser 1/8 5052', [disc('tool', 'sheet', xt, 'x', J7M['d'] / 2 + 0.002, T, pattern(0.0, 0.0, J7M['out'], 0.0))])
    if NUB:
        P += part('nub', 'laser 1/2 6061', [Gm.cylinder('tool', 'nub', (xt + T, 0, Z_SH), (xt + T + NUB_L, 0, Z_SH), J7M['d'] / 2 + 0.002)])
    return P


def bones():
    """Upper arm, forearm, wrist and tool as bones (see ROSE_ARM_FRAME)."""
    if KIT:
        return kit_frame()
    P = []
    BONE_PARTS.clear()
    ku, kf = bones_tubes()
    T = T_PL
    sb = []                                            # the shoulder bone's prims
    # ---- upper: the shoulder knuckle (twin: the centre web between the two J2 backs; single: on J2's back,
    #      where the fork's holder B was, so the turret's straddle is unchanged), a neck to J3's back flange
    if TWIN_SH:
        kp, xs = knuckle_pitch('upper', J2M, 0.0, -T / 2, T / 2, pattern(0.0, 0.0, J2M['back']) + [circ(0.0, 0.0, bhole(J2M))], 1, ku)
        sb += kp[:1]                                   # the web; its wall spans the axis already
        D = SCS_TUBE[ku][0]
        rs = D / 2 + SOCK_W
        sb.append(('upper', 'knuckle', (xs - TW, 0.0, Z_SH), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0),
                  [('line', (-rs, -rs), (rs, -rs)), ('line', (rs, -rs), (rs, rs)), ('line', (rs, rs), (-rs, rs)), ('line', (-rs, rs), (-rs, -rs))], (TW, 0.0, 0.0)))
        P += motor_prims('upper', J2M, 'y', 0.0, SH_BACK)
        P += motor_prims('upper', J2M, 'y', 0.0, -SH_BACK, -1)
    else:
        kp, xs = knuckle_pitch('upper', J2M, 0.0, -SH_PB - T / 2, -SH_PB + T / 2, pattern(0.0, 0.0, J2M['back']) + [circ(0.0, 0.0, bhole(J2M))], 1, ku)
        sb += kp[:2]
        P += motor_prims('upper', J2M, 'y', 0.0, SH_BACK)
    D, tw = SCS_TUBE[ku]
    rs = D / 2 + SOCK_W
    kr, xf = knuckle_roll('upper', J3M, X3_CP, J3M['back'], -1, ku, math.pi / 4, socket=False)
    sb += kr
    sb.append(ring('upper', 'knuckle', (xs, 0.0, Z_SH), (X3_CP, 0.0, Z_SH), rs, D / 2 - tw))   # the neck: one billet with both ends
    P += part('shoulder-bone', 'cnc', sb)
    P += motor_prims('upper', J3M, 'x', 0.0, X3_CP + T)
    # ---- upperd: J3 output flange + socket, tube, J4 body knuckle on J4's back face
    kr, x0 = knuckle_roll('upperd', J3M, X3_OUT, J3M['out'], 1, ku, math.pi / 6)
    kp, x1 = knuckle_pitch('upperd', J4M, UPPER, -EL_PB - T / 2, -EL_PB + T / 2, pattern(0.0, 0.0, J4M['back']) + [circ(0.0, 0.0, bhole(J4M))], -1, ku)
    if x1 - x0 < 2 * SOCK_L + 0.020:   # too short for a tube between two sockets (lymb mini): one billet, J3 out to J4 body
        P += part('elbow-bone', 'cnc', kr + kp + [ring('upperd', 'knuckle', (x0, 0.0, Z_SH), (x1, 0.0, Z_SH), rs, D / 2 - tw)])
    else:
        P += part('j3-out-knuckle', 'cnc', kr) + part('j4-body-knuckle', 'cnc', kp)
        P += part('upper-tube', 'tube', [tube_seg('upperd', ku, x0, x1)])
    P += motor_prims('upperd', J4M, 'y', UPPER, EL_BACK)
    # ---- fore: J4 output knuckle, tube; yoke: J6 body knuckle (bolted: no J5)
    S = stations()
    x_ep, xt = S['x_ep'], S['xt']
    kp, x0 = knuckle_pitch('fore', J4M, UPPER, EL_OUT, EL_OUT + TK, pattern(0.0, 0.0, J4M['out']) + [circ(0.0, 0.0, 0.006)], 1, kf)
    P += part('j4-out-knuckle', 'cnc', kp)
    kp, x1 = knuckle_pitch('yoke', J6M, W, WR_BACK - TK, WR_BACK, pattern(0.0, 0.0, J6M['back']) + [circ(0.0, 0.0, min(0.010, bhole(J6M)))], -1, kf)
    P += part('j6-body-knuckle', 'cnc', kp)
    P += part('forearm-tube', 'tube', [tube_seg('fore', kf, x0, x1)])
    P += motor_prims('yoke', J6M, 'y', W, WR_BACK)
    # ---- wrist: one L knuckle - a face plate on J6's output, its wall is J7's back flange at x_ep
    D = SCS_TUBE[kf][0]
    r6 = J6M['d'] / 2 + 0.002
    h = max(J7M['d'] / 2 + 0.002, 0.012)
    L = x_ep + T - W
    tt = (math.sqrt(max(r6 * r6 - h * h, 0.0)), min(h, r6))
    ol = [('line', (L, -h), (L, h)), ('line', (L, h), tt), ('arc', tt, (tt[0], -tt[1]), (0.0, 0.0), True), ('line', (tt[0], -tt[1]), (L, -h))]
    wl = [('wrist', 'knuckle', (W, WR_OUT, Z_SH), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0), ol, (0.0, TK, 0.0), pattern(0.0, 0.0, J6M['out']) + [circ(0.0, 0.0, 0.004)])]
    ya, yb = -h, WR_OUT + TK
    ol = [('line', (ya, -h), (yb, -h)), ('line', (yb, -h), (yb, h)), ('line', (yb, h), (ya, h)), ('line', (ya, h), (ya, -h))]
    wl.append(('wrist', 'knuckle', (x_ep, 0.0, Z_SH), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), ol, (T, 0.0, 0.0),
               pattern(0.0, 0.0, J7M['back'], math.pi / 4) + [circ(0.0, 0.0, 0.006)]))
    P += part('wrist-l', 'cnc', wl)
    P += motor_prims('wrist', J7M, 'x', 0.0, x_ep + T)
    # ---- tool: unchanged
    P += part('tool-disc', 'laser 1/8 5052', [disc('tool', 'sheet', xt, 'x', J7M['d'] / 2 + 0.002, T, pattern(0.0, 0.0, J7M['out'], 0.0))])
    if NUB:
        P += part('nub', 'laser 1/2 6061', [Gm.cylinder('tool', 'nub', (xt + T, 0, Z_SH), (xt + T + NUB_L, 0, Z_SH), J7M['d'] / 2 + 0.002)])
    return P


def flange_x():
    """Shoulder axis to the jaw tips (m), or to the nub's face when the arm ships with a nub."""
    if NUB:
        return stations()['xt'] + T_PL + NUB_L
    return stations()['xt'] + T_PL + EDU['d'] + JAW


# ---------------------------------------------------------------- cable (bus + camera, one bundle)
R_CABLE = 0.0015       # v6.1: flat high-flex cable, ~3 mm thick


def cable_points(T):
    """Harness centreline, base to gripper. Inside links it runs along the centreline (seen through the
    windows). At each pitch joint: out through parent plate B, in the CABLE_GAP to the sleeve, along the
    axis (twist only), under the hub cap, back in through child plate B. Roll joints: inside the link
    ends, through their cassettes."""
    z = Z_SH
    pts = []
    def P(link, p):
        pts.append(xf(T, link, p))
    D = 2 * R_CABLE

    def coil(link, x0, x1, r, zc, turns=0.75, n=14):
        """A service loop for a roll joint: the harness wraps 3/4 turn round the cartridge (it unwinds
        +/- 180 deg of roll without tension), starting and ending under it."""
        for k in range(n + 1):
            t = k / n
            a = -math.pi / 2 + 2 * math.pi * turns * t
            P(link, (x0 + (x1 - x0) * t, r * math.cos(a), zc + r * math.sin(a)))

    def crossing(holder, straddler, x, pb, cb, r_h, r_s, d_h, d_s, from_holder):
        """One pitch joint. The holder carries the motor between its plates (plate B at -pb); the
        straddler's plate B is at -cb, outside it. In the CABLE_GAP between them each leg lies flat
        on its own plate; they meet on the axis inside the sleeve and turn under the hub cap - the
        only length that twists. The holder's leg leaves through its plate just outside the motor
        (r_h), under the straddler's lobe, so it is covered; the straddler's leg enters its own link
        beyond the holder's lobe (r_s), on the inside of its own plate. d_h, d_s: (dx, dz) directions."""
        y_h = -(pb + T_PL / 2 + R_CABLE + 0.001)
        y_s = -(cb - T_PL / 2 - R_CABLE - 0.001)
        y_cap = -(cb + T_PL / 2 + 0.005)
        at = lambda r, d: (x + d[0] * r, z + d[1] * r)
        hx, hz = at(r_h, d_h)
        sx, sz = at(r_s, d_s)
        cx, cz = at(0.014, d_s)
        seq = [(holder, (hx, -pb + T_PL + R_CABLE, hz)), (holder, (hx, y_h, hz)), (holder, (x, y_h, z)),
               (straddler, (x, y_cap, z)), (straddler, (cx, y_cap, cz)), (straddler, (cx, y_s, cz)),
               (straddler, (sx, y_s, sz)), (straddler, (sx, -cb + T_PL + R_CABLE, sz))]
        if not from_holder:
            seq = seq[::-1]
        for link, pt in seq:
            P(link, pt)

    zt = 0.006 + J1M['L']
    # base: in through the foot, up the yaw collar (cassette), into the turret, up inside its back plate
    P('base', (-(R_FOOT - 0.005), 0.0, 0.003))
    P('base', (-J1M['d'] / 2 - 0.004, 0.0, 0.003))
    P('base', (-J1M['d'] / 2 - 0.004, 0.0, zt - 0.010))
    P('turret', (-0.030, 0.0, zt + 0.012))
    P('turret', (0.0, -SH_CB + T_PL + R_CABLE, zt + 0.012))
    # shoulder: from the turret (straddler, leg coming up from below) into the upper arm (holder)
    crossing('upper', 'turret', 0.0, SH_PB, SH_CB, J2M['d'] / 2 + 0.004, R_LOBE_SH + 0.012, (1, 0), (0, -1), from_holder=False)
    if V10:   # under the J3 cartridge (its cassette), then down the middle of the distal upper arm
        r3 = J3M['d'] / 2 + 0.006
        P('upper', (0.070, 0.0, z))
        P('upper', (X3_CP - 0.008, 0.0, z))
        P('upper', (X3_CP - 0.004, 0.0, z - r3))
        # v10.2: the loop wraps the cartridge (fixed to the stator side) and hands over to the rotor side only
        # PAST the bridge, where the roll's chord can sweep through the axis without meeting a motor
        coil('upper', X3_CP + T_PL + 0.006, X3_OUT + T_PL + 0.003, J3M['d'] / 2 + R_CABLE + 0.0025, z)
        P('upperd', (X3_OUT + T_PL + 0.010, 0.0, z - r3 + 0.004))
        P('upperd', (X3_OUT + 0.020, 0.0, z))
        P('upperd', (max(UPPER - 0.090, X3_OUT + 0.030), 0.0, z))   # lymb-mini: never back past the cartridge
    else:
        P('upper', (0.090, 0.0, z))
        P('upper', (UPPER - 0.090, 0.0, z))                    # the design line: down the middle of the arm
    crossing('upperd' if V10 else 'upper', 'fore', UPPER, EL_PB, EL_CB, J4M['d'] / 2 + 0.004, R_LOBE_EL + 0.012, (-1, 0), (1, 0), from_holder=True)
    S = stations()
    x5, x_cp, x_ep, xt = S['x5'], S['x_cp'], S['x_ep'], S['xt']
    P('fore', (UPPER + 0.080, 0.0, z))
    P('fore', (x_cp - 0.012, 0.0, z))
    P('fore', (x_cp - 0.006, 0.0, z - J5M['d'] / 2 - 0.006))          # out under the end plate
    P('fore', (x5 - 0.004, 0.0, z - J5M['d'] / 2 - 0.006))            # along under the J5 cartridge
    P('yoke', (x5 + 0.010, 0.0, z - J5M['d'] / 2 - 0.006))
    crossing('yoke', 'wrist', W, WR_PB, WR_CB, J6M['d'] / 2 + 0.004, R_LOBE6W + 0.010, (-1, 0), (1, 0), from_holder=True)
    P('wrist', (x_ep - 0.008, 0.0, z - J7M['d'] / 2 - 0.006))
    if V10:   # v10.1: J7 service loop round the cartridge
        coil('wrist', x_ep + T_PL + 0.006, xt + T_PL + 0.001, J7M['d'] / 2 + 0.002 + R_CABLE + 0.0008, z)   # outside the tool flange too   # hands over past the flange
    else:
        P('wrist', (xt - 0.004, 0.0, z - J7M['d'] / 2 - 0.006))           # along under the J7 cartridge
    if NUB:
        P('tool', (xt + T_PL + 0.004, 0.0, z - J7M['d'] / 2 - 0.004))   # to the nub's contacts
    else:
        P('tool', (xt + 0.004 + EDU['d'] / 2, -EDU['L'] / 2 - 0.004, z - 0.010))
    return pts


def cable_prims(T):
    pts = cable_points(T)
    out = []
    for a, b in zip(pts, pts[1:]):
        if norm(sub(b, a)) > 1e-4:
            out.append(Gm.cylinder('x', 'cable', a, b, R_CABLE))
    return out, pts


MATERIALS = ('[material "actuator" 0.09 0.09 0.10 0.6 0.5]\n[material "sheet" 0.84 0.85 0.86 0.9 0.32]\n'
             '[material "bar" 0.62 0.64 0.67 0.95 0.45]\n[material "cover" 0.30 0.31 0.33 0.8 0.5]\n'
             '[material "base" 0.20 0.21 0.22 0.85 0.45]\n[material "sleeve" 0.90 0.55 0.15 0.9 0.3]\n[material "cap" 0.90 0.55 0.15 0.9 0.3]\n[material "printed" 0.20 0.21 0.22 0.0 0.6]\n'
             '[material "knuckle" 0.07 0.07 0.08 0.9 0.38]\n[material "kitplate" 0.10 0.10 0.11 0.9 0.40]\n[material "tube" 0.80 0.81 0.83 0.95 0.30]\n'
             '[material "cassette" 0.90 0.55 0.15 0.9 0.3]\n[material "collar" 0.20 0.21 0.22 0.85 0.45]\n[material "collar_turn" 0.84 0.85 0.86 0.9 0.32]\n[material "cable" 0.95 0.40 0.10 0.0 0.6]\n')


def world_loon(q, at=(0.0, 0.0, 0.0), prefix='', header=True, R0=I3, skip=(), cable=True):
    """The posed arm as loon. The base frame is placed by rotation R0 then offset at (m); prefix keeps
    names unique when several arms share one scene; header=False leaves out the comment and
    materials; skip is a set of (link, mat) or link names to leave out (e.g. the foot when mounted)."""
    T0 = fk(q)
    T = {k: (mm_(R0, Rk), add(mv(R0, tk), at)) for k, (Rk, tk) in T0.items()}
    L = ['; rose arm - fork concept v1. GENERATED by arm/rose_fork.py', MATERIALS] if header else []
    roots = []
    for i, p in enumerate(build()):
        link, mat, o, u, v, ol, vec = p[:7]
        holes = p[7] if len(p) > 7 else []
        if link in skip or (link, mat) in skip:
            continue
        # Emitted in the link's own frame under one rigid [translate [rotate]]: between frames
        # only the placement changes, so the renderer's shape cache hits.
        R, t = T[link]
        O = sub(o, ORIGIN[link])
        body = prim_loon((link, mat, O, u, v, ol, vec))
        for h in holes:
            # the cutter: same sketch frame, started 1 mm behind the plate and 2 mm longer than it
            n = unit(vec)
            cut = prim_loon((link, mat, sub(O, mul(n, 0.001)), u, v, h, add(vec, mul(n, 0.002))))
            body = '[difference %s %s]' % (cut, body)
        body = place_loon(R, t, body)
        L.append('[let %sp%d %s]' % (prefix, i, body))
        roots.append('[root %sp%d "%s"]' % (prefix, i, mat))
    cp, pts = cable_prims(T) if (cable and not BONES) else ([], [])   # bones: the harness runs inside the tubes
    for i, p in enumerate(cp):
        link, mat, o, u, v, ol, vec = p[:7]
        L.append('[let %sc%d %s]' % (prefix, i, prim_loon(p)))
        roots.append('[root %sc%d "cable"]' % (prefix, i))
    for i, p in enumerate(pts):
        L.append('[let %sk%d [translate %.3f %.3f %.3f [sphere %.3f]]]' % (prefix, i, p[0] * 1e3, p[1] * 1e3, p[2] * 1e3, R_CABLE * 1e3))
        roots.append('[root %sk%d "cable"]' % (prefix, i))
    return '\n'.join(L + [''] + roots) + '\n'


def euler_xyz(R):
    """Degrees (a, b, c) with R = Rx(a) Ry(b) Rz(c): the matrix vcad's [rotate a b c] composes to."""
    b = math.asin(max(-1.0, min(1.0, R[0][2])))
    if abs(R[0][2]) < 1 - 1e-9:
        a, c = math.atan2(-R[1][2], R[2][2]), math.atan2(-R[0][1], R[0][0])
    else:
        a, c = math.atan2(R[2][1], R[1][1]), 0.0
    return tuple(math.degrees(x) for x in (a, b, c))


def place_loon(R, t, body):
    a, b, c = euler_xyz(R)
    return '[translate %.4f %.4f %.4f [rotate %.7f %.7f %.7f %s]]' % (t[0] * 1e3, t[1] * 1e3, t[2] * 1e3, a, b, c, body)


# ---------------------------------------------------------------- numbers
def area2d(ol, step=0.002):
    """True area of a closed 2D outline (lines and arcs), by sampling it."""
    pts = []
    for it in ol:
        if it[0] == 'line':
            pts.append(it[1])
        else:
            p, q, c, ccw = it[1], it[2], it[3], it[4]
            r = math.hypot(p[0] - c[0], p[1] - c[1])
            a0 = math.atan2(p[1] - c[1], p[0] - c[0])
            a1 = math.atan2(q[1] - c[1], q[0] - c[0])
            da = (a1 - a0) % (2 * math.pi) if ccw else -((a0 - a1) % (2 * math.pi))
            if abs(da) < 1e-9:
                da = 2 * math.pi if ccw else -2 * math.pi
            n = max(4, int(abs(da) * r / step))
            pts += [(c[0] + r * math.cos(a0 + da * k / n), c[1] + r * math.sin(a0 + da * k / n)) for k in range(n)]
    a = 0.0
    for i in range(len(pts)):
        x1, y1 = pts[i]
        x2, y2 = pts[(i + 1) % len(pts)]
        a += x1 * y2 - x2 * y1
    return abs(a) / 2


def prim_mass(p):
    """Mass of one primitive (windows subtracted when the 8th element lists them). Actuators: None."""
    link, mat, o, u, v, ol, vec = p[:7]
    if mat == 'actuator':
        return None
    if mat == 'bar':
        return 0.44 * norm(vec)
    rho = {'sheet': 2680, 'cover': 2680, 'base': 2680, 'sleeve': 7800, 'cassette': 1200, 'cap': 2680,
           'printed': 1250, 'collar': 2680, 'collar_turn': 2680, 'nub': 2680, 'knuckle': 2700, 'tube': 2700, 'kitplate': 2700}.get(mat, 0.0)
    area = area2d(ol) - sum(area2d(h) for h in (p[7] if len(p) > 7 else []))
    m = rho * area * norm(vec)
    if mat == 'cover':
        pass               # v9: covers are plain 3 mm, tabbed - mass as drawn
    return m


def summary():
    by = {}
    for p in build():
        m = prim_mass(p)
        if m is None:
            continue
        by[p[0]] = by.get(p[0], 0.0) + m
    act = 3 * RS06['kg'] + 3 * RS00['kg'] + EDU['kg']
    struct = sum(by.values())
    print('fork concept v1, 6 DOF')
    print('  reach shoulder -> flange  %.0f mm' % ((W + 0.040 + 0.008 + RS00['L'] + 0.004 + EDU['L'] + 0.060) * 1e3))
    print('  widths: turret %.0f, upper %.0f -> %.0f, forearm %.0f -> %.0f, wrist %.0f mm (outer)' % (
        2e3 * (Y_TURRET + T_PL / 2), 2e3 * (Y_UPPER_PROX + T_PL / 2), 2e3 * (Y_UPPER_DIST + T_PL / 2),
        2e3 * (Y_FORE_PROX + T_PL / 2), 2e3 * (Y_FORE_DIST + T_PL / 2), 2e3 * (Y_WRIST + T_PL / 2)))
    print('  structure by link: ' + ', '.join('%s %.2f' % (k, v) for k, v in by.items()))
    print('  actuators %.2f kg (RS06 x3, RS00 x3, EduLite)   structure %.2f kg   total ~%.2f kg + harness' % (act, struct, act + struct))


if __name__ == '__main__':
    if len(sys.argv) > 1 and sys.argv[1] == '--summary':
        summary()
        sys.exit()
    q = {}
    if len(sys.argv) > 1:
        q = {k: math.radians(v) for k, v in json.loads(open(sys.argv[1]).read() if os.path.exists(sys.argv[1]) else sys.argv[1]).items()}
    sys.stdout.write(world_loon(q))
