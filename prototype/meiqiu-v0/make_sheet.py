"""煤球占位精灵图 v0 生成器（原创程序绘制，仅验证管线，非最终美术）。
布局: 8 列 x 18 行, 每帧 128x128, 总 1024x2304
行: 0-7 move_e/se/s/sw/w/nw/n/ne, 8 idle, 9 rest, 10 click_left,
11 click_right, 12 click_middle, 13 scroll, 14 shake, 15 stretch, 16 loading, 17 meow
"""
import math
from PIL import Image, ImageDraw

FW=FH=128; COLS=8; ROWS=18
BODY=(38,36,44,255); BELLY=(58,54,66,255); EYE=(245,197,66,255)
PINK=(244,143,177,255); WHITE=(255,255,255,255)

def cat(d, cx, cy, s=1.0, eye_open=1.0, paw_l=0, paw_r=0, tilt=0, squash=1.0, mouth=0, tail=0, ears=1.0, zzz=False, hearts=False):
    # tail
    tx, ty = cx-34*s, cy+18*s+tail
    d.line([cx-22*s,cy+22*s,tx,ty,tx-8*s,ty-16*s], fill=BODY, width=max(3,int(9*s)))
    # ears
    for sgn in (-1,1):
        ex=cx+sgn*24*s
        d.polygon([(ex-13*s,cy-26*s),(ex+11*s,cy-30*s),(ex+sgn*2*s,cy-52*s*ears)], fill=BODY)
        d.polygon([(ex-6*s,cy-30*s),(ex+5*s,cy-32*s),(ex+sgn*1*s,cy-44*s*ears)], fill=PINK)
    # body (round 煤球)
    w,h=42*s,38*s*squash
    d.ellipse([cx-w,cy-h,cx+w,cy+h], fill=BODY)
    d.ellipse([cx-20*s,cy+8*s,cx+20*s,cy+34*s*squash], fill=BELLY)
    # paws
    for sgn,off in ((-1,paw_l),(1,paw_r)):
        px,py=cx+sgn*26*s, cy+30*s*squash-off
        d.ellipse([px-11*s,py-8*s,px+11*s,py+8*s], fill=BODY)
        d.ellipse([px-5*s,py-3*s,px+5*s,py+4*s], fill=PINK)
    # eyes
    for sgn in (-1,1):
        ex,ey=cx+sgn*16*s,cy-8*s
        if eye_open>0.4:
            d.ellipse([ex-6*s,ey-8*s*eye_open,ex+6*s,ey+8*s*eye_open], fill=EYE)
            d.ellipse([ex-2.5*s,ey-5*s,ex+2.5*s,ey+5*s], fill=(20,18,24,255))
            d.ellipse([ex+1*s,ey-5*s,ex+4*s,ey-2*s], fill=WHITE)
        else:
            d.arc([ex-7*s,ey-4*s,ex+7*s,ey+6*s],0,180,fill=EYE,width=max(2,int(3*s)))
    # nose/mouth/whiskers
    d.polygon([(cx-4*s,cy+4*s),(cx+4*s,cy+4*s),(cx,cy+8*s)], fill=PINK)
    if mouth:
        d.ellipse([cx-6*s,cy+9*s,cx+6*s,cy+19*s], fill=(120,50,60,255))
    else:
        d.arc([cx-9*s,cy+4*s,cx,cy+13*s],0,90,fill=(200,190,200,255),width=2)
        d.arc([cx,cy+4*s,cx+9*s,cy+13*s],90,180,fill=(200,190,200,255),width=2)
    for sgn in (-1,1):
        for i,dy in enumerate((-2,3,8)):
            d.line([cx+sgn*22*s,cy+dy*s,cx+sgn*40*s,cy+(dy-3+i*3)*s],fill=(210,205,215,160),width=2)
    if zzz:
        d.text((cx+30*s,cy-46*s),"Z",fill=(140,170,255,255))
        d.text((cx+40*s,cy-58*s),"Z",fill=(140,170,255,200))
    if hearts:
        for hx,hy in ((-38,-34),(36,-40),(0,-54)):
            x,y=cx+hx*s,cy+hy*s
            d.ellipse([x-6,y-6,x,y+2],fill=PINK); d.ellipse([x,y-6,x+6,y+2],fill=PINK)
            d.polygon([(x-6,y),(x+6,y),(x,y+9)],fill=PINK)

img=Image.new("RGBA",(FW*COLS,FH*ROWS),(0,0,0,0))
for row in range(ROWS):
    for col in range(COLS):
        f=Image.new("RGBA",(FW,FH),(0,0,0,0)); d=ImageDraw.Draw(f)
        ph=col/COLS*2*math.pi; cx,cy=64,70
        if row<8:  # move 8 dirs: bob + paw alternation, slight lean by dir
            bob=abs(math.sin(ph))*6; lean=[6,5,0,-5,-6,-5,0,5][row]
            cat(d,cx+lean,cy-bob,paw_l=max(0,math.sin(ph))*14,paw_r=max(0,-math.sin(ph))*14,tail=math.sin(ph)*6)
        elif row==8: cat(d,cx,cy+math.sin(ph)*2,eye_open=0.15 if col==6 else 1.0,tail=math.sin(ph)*4)
        elif row==9: cat(d,cx,cy+10,squash=0.78,eye_open=0,zzz=col%2==0)
        elif row==10: cat(d,cx,cy,paw_l=[0,10,24,30,30,18,6,0][col])
        elif row==11: cat(d,cx,cy,paw_r=[0,10,24,30,30,18,6,0][col])
        elif row==12: cat(d,cx,cy-[0,4,10,14,14,8,2,0][col],paw_l=[0,12,26,32,32,20,8,0][col],paw_r=[0,12,26,32,32,20,8,0][col])
        elif row==13: cat(d,cx,cy,squash=1+math.sin(ph)*0.12,eye_open=0.6)
        elif row==14: cat(d,cx+math.sin(ph*2)*8,cy-abs(math.sin(ph))*10,eye_open=0.2,hearts=col%2==0)
        elif row==15: cat(d,cx,cy+6,squash=0.85+col*0.03,paw_l=col*3,paw_r=col*3,eye_open=0.4)
        elif row==16: cat(d,cx,cy,paw_l=max(0,math.sin(ph*2))*16,paw_r=max(0,-math.sin(ph*2))*16,mouth=1 if col%4==2 else 0)
        else: cat(d,cx,cy,mouth=1 if 1<=col<=5 else 0,eye_open=0.5)
        img.paste(f,(col*FW,row*FH),f)
img.save("meiqiu_sheet_v0.png")
print("saved",img.size)
