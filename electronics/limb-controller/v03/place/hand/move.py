"""move.py board REF x y rot SIDE(F|B): hand-move a footprint (logs to HANDROUTE.md)."""
import pcbnew,sys
b=pcbnew.LoadBoard(sys.argv[1]); r=sys.argv[2]; x,y,rot=map(float,sys.argv[3:6]); side=sys.argv[6]
f=b.FindFootprintByReference(r); old=(pcbnew.ToMM(f.GetPosition().x),pcbnew.ToMM(f.GetPosition().y),'B' if f.IsFlipped() else 'F')
if (side=='B')!=f.IsFlipped(): f.Flip(f.GetPosition(),pcbnew.FLIP_DIRECTION_TOP_BOTTOM if hasattr(pcbnew,'FLIP_DIRECTION_TOP_BOTTOM') else False)
f.SetPosition(pcbnew.VECTOR2I(pcbnew.FromMM(x),pcbnew.FromMM(y))); f.SetOrientationDegrees(rot)
pcbnew.SaveBoard(sys.argv[1],b)
for p in f.Pads(): print(p.GetNumber(),p.GetNetname(),round(pcbnew.ToMM(p.GetPosition().x),3),round(pcbnew.ToMM(p.GetPosition().y),3))
open(__file__.rsplit('/',3)[0]+'/HANDROUTE.md','a').write('- moved %s from (%.2f,%.2f,%s) to (%.2f,%.2f) rot %g %s\n'%(r,*old,x,y,rot,side))
