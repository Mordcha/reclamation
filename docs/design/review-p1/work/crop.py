import sys
from PIL import Image, ImageDraw
E='/workspace/claim/spike-audit/evidence/p1/'; V='/workspace/design/reclamation/v1/shots/roomy-tiles--paper--'
def crop(name, box, scale=2, out=None, w1280=False):
    a=Image.open(V+name+'.png').convert('RGB').crop(box)
    b=Image.open(E+name+('-w1280' if w1280 else '')+'.png').convert('RGB').crop(box)
    W,H=a.size
    c=Image.new('RGB',(W*scale, H*scale*2+30),'white')
    c.paste(a.resize((W*scale,H*scale),Image.NEAREST),(0,0))
    c.paste(b.resize((W*scale,H*scale),Image.NEAREST),(0,H*scale+30))
    d=ImageDraw.Draw(c); d.text((4,H*scale+8),'^ v1 lock   v build',fill='red')
    c.save(out or f'{name}_{box[0]}_{box[1]}.png')
if __name__=='__main__':
    n=sys.argv[1]; box=tuple(map(int,sys.argv[2].split(','))); s=int(sys.argv[3]) if len(sys.argv)>3 else 2
    crop(n,box,s,sys.argv[4] if len(sys.argv)>4 else None)
