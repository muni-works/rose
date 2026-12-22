# split.py : Q2/Q3 current split on true copper, FET tabs/pads equipotential, over FET spread. Star from 3 pairwise solves per side.
import sys; sys.argv=['x','s3.json','none','.1']
exec(open('dcq.py').read().split("if __name__")[0])
import re
from concurrent.futures import ThreadPoolExecutor,ProcessPoolExecutor
J=[('VIN_S','RS1','Q2',30),('VIN_S','RS1','Q3',30),('VIN_S','Q2','Q3',30),('VBUS48','Q2','Q3',30)]+[('VBUS48',q,f'RS1{n}',30) for q in('Q2','Q3') for n in(1,2,3,4)]
if __name__=='__main__':
    G=.2
    with ProcessPoolExecutor(6) as ex: R={a[:3]:float(re.search(r'R=([\d.]+)',r)[1]) for a,r in ex.map(solve,J)}
    a,b,c=R['VIN_S','RS1','Q2'],R['VIN_S','RS1','Q3'],R['VIN_S','Q2','Q3']; i2,i3=(a+c-b)/2,(b+c-a)/2
    print({k:v for k,v in R.items()}); print('in legs',round(i2,3),round(i3,3))
    for n in(1,2,3,4):
        a,b,c=R['VBUS48','Q2',f'RS1{n}'],R['VBUS48','Q3',f'RS1{n}'],R['VBUS48','Q2','Q3']; o2,o3=(a+c-b)/2,(b+c-a)/2
        S=lambda r2,r3:(i3+o3+r3)/(i2+o2+r2+i3+o3+r3)*100
        print('load at RS1%d legs %.2f/%.2f  Q2 share %%: equal 1.5: %.0f; Q2 1.2/Q3 1.5: %.0f; Q2 1.5/Q3 1.2: %.0f; Q2 1.0/Q3 1.5: %.0f; copper +20%% on Q3 leg: %.0f'%(n,o2,o3,S(1.5,1.5),S(1.2,1.5),S(1.5,1.2),S(1.0,1.5),(1.2*(i3+o3)+1.5)/(i2+o2+1.2*(i3+o3)+3)*100))
