import pcbnew,json,sys
b=pcbnew.LoadBoard(sys.argv[1]); json.dump({f.GetReference():(f.GetPosition().x/1e6,f.GetPosition().y/1e6,f.GetOrientationDegrees(),f.IsFlipped()) for f in b.GetFootprints()},open(sys.argv[2],'w'))
