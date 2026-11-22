#!/usr/bin/env python3
"""WCAG 2.2 contrast for every text/background pair used in the r1 mockups."""
import json, sys
def lum(h):
    h=h.lstrip('#'); c=[int(h[i:i+2],16)/255 for i in (0,2,4)]
    c=[x/12.92 if x<=0.04045 else ((x+0.055)/1.055)**2.4 for x in c]
    return 0.2126*c[0]+0.7152*c[1]+0.0722*c[2]
def ratio(a,b):
    la,lb=sorted([lum(a),lum(b)],reverse=True); return (la+0.05)/(lb+0.05)
P={
 'Paper':dict(page='#FFFFFF',card='#F7F7F5',side='#F3F2EF',strip='#EDECE8',text='#191919',sec='#45443F',
   accent='#124E83',onaccent='#FFFFFF',accentsoft='#E6EEF6',soon='#6B4600',late='#8E2A17',done='#1D5C33',info='#124E83',line='#8A8883'),
 'High Desert':dict(page='#F4F1EA',card='#FBF9F5',side='#EBE5D8',strip='#E3DBCB',text='#1C1914',sec='#4A4238',
   accent='#2A513A',onaccent='#FFFFFF',accentsoft='#E1E8DF',soon='#664200',late='#8A3122',done='#2A513A',info='#2D4A63',line='#857A69'),
}
# (label, fg, bg, tier) tier main>=7, sec>=4.5, ui>=3
PAIRS=[('Main text on page','text','page','main'),('Main text on card','text','card','main'),('Main text on sidebar','text','side','main'),
 ('Main text on photo label strip','text','strip','main'),('Main text on selected item','text','accentsoft','main'),
 ('Button label on main button','onaccent','accent','main'),('Link / accent text on page','accent','page','main'),('Accent text on card','accent','card','main'),
 ('Secondary text on page','sec','page','main'),('Secondary text on card','sec','card','main'),('Secondary text on sidebar','sec','side','main'),('Secondary text on strip','sec','strip','main'),
 ('Status Due soon on card','soon','card','main'),('Status Overdue on card','late','card','main'),('Status Done on card','done','card','main'),('Status Due soon on page','soon','page','main'),('Status Overdue on page','late','page','main'),('Status Done on page','done','page','main'),('Status In progress on card','info','card','main'),
 ('Secondary text on selected item','sec','accentsoft','main'),('Accent text on selected item','accent','accentsoft','main'),('Accent text on sidebar','accent','side','main'),
 ('Borders and input outlines on card','line','card','ui'),('Borders on page','line','page','ui')]
MIN={'main':7.0,'sec':4.5,'ui':3.0}
out=[];fail=0
for pn,p in P.items():
    for lab,f,b,t in PAIRS:
        r=ratio(p[f],p[b]); ok=r>=MIN[t]; fail+=not ok
        out.append(dict(palette=pn,pair=lab,fg=p[f],bg=p[b],ratio=round(r,2),need=MIN[t],ok=ok))
if '--json' in sys.argv: print(json.dumps(dict(palettes=P,pairs=out),indent=1))
else:
    for o in out: print(f"{o['palette']:12} {o['pair']:38} {o['fg']} on {o['bg']}  {o['ratio']:5.2f}:1  need {o['need']}  {'PASS' if o['ok'] else 'FAIL'}")
    print('FAILS',fail)
sys.exit(1 if fail else 0)
