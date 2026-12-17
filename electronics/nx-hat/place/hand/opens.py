"""List DRC's unconnected pairs: net, the two items and where they are.   opens.py drc.json"""
import json, sys
d = json.load(open(sys.argv[1]))
for i, u in enumerate(d.get('unconnected_items', [])):
    it = u['items']
    print('%2d  ' % i + '  |  '.join('%s @(%.2f,%.2f)' % (x['description'], x['pos']['x'], x['pos']['y']) for x in it))
