"""A piece of the army maps with the game's own grid on it."""
import sys;sys.path.insert(0,'/tmp/work')
import numpy as np,cv2; from grid import *
rgb=np.load('g/topo5.npy',mmap_mode='r')
def view(e,n,w,h,out,px=1500,src=rgb,shift=(160,-35),roads=False):
    x0=(e+shift[0])//5; y1=(DEEP-(n+shift[1]))//5; y0=y1-h//5
    a=np.zeros((h//5,w//5,3),np.uint8); xs,ys=max(x0,0),max(y0,0); p=np.asarray(src[ys:y1,xs:x0+w//5]); a[ys-y0:ys-y0+p.shape[0],xs-x0:xs-x0+p.shape[1]]=p
    k=px/(w/5); a=cv2.resize(a,(px,int(h/5*k)),interpolation=cv2.INTER_AREA if k<1 else cv2.INTER_CUBIC)[...,::-1].copy()
    step=5000 if w>30000 else 2000 if w>9000 else 1000
    for g in range((e//step+1)*step,e+w,step):
        x=int((g-e)/w*px); cv2.line(a,(x,0),(x,a.shape[0]),(255,60,0),1); cv2.putText(a,f'{g/1000:g}',(x+2,14),0,.5,(255,0,0),2)
    for g in range((n//step+1)*step,n+h,step):
        y=int((n+h-g)/h*a.shape[0]); cv2.line(a,(0,y),(px,y),(255,60,0),1); cv2.putText(a,f'{g/1000:g}',(2,y-3),0,.5,(255,0,0),2)
    cv2.imwrite(out,a)
if __name__=='__main__': view(*map(int,sys.argv[1:5]),sys.argv[5])
