"""Houses: the round black dots of the army maps."""
import sys,json;sys.path.insert(0,'/tmp/work')
import numpy as np,cv2; from grid import *; from hand import *
rgb=np.load('g/topo5.npy',mmap_mode='r'); H,W=rgb.shape[:2]; K=lambda r:cv2.getStructuringElement(cv2.MORPH_ELLIPSE,(2*r+1,2*r+1))
b=np.zeros((H,W),np.uint8)
for a in range(0,H,1000): s=np.asarray(rgb[a:a+1000]); m=s.max(2); b[a:a+1000]=(m<120)&(m>0)
from skimage.feature import peak_local_max
o=cv2.morphologyEx(b,cv2.MORPH_OPEN,K(6)); d=cv2.GaussianBlur(cv2.distanceTransform(o,cv2.DIST_L2,5),(0,0),1.2)
p=peak_local_max(d,min_distance=8,threshold_abs=5.6,exclude_border=False); v=d[p[:,0],p[:,1]]; p=p[v<13]; print('dots',len(p))
xy=np.c_[p[:,1]*5+2.5-160,DEEP-(p[:,0]*5+2.5)+35]
rails=np.concatenate([np.array(v) for v in json.load(open('g/rails.json')).values()])
from scipy.spatial import cKDTree
xy=xy[cKDTree(rails).query(xy)[0]>45]
q=np.load('g/areas10.npy'); c=np.clip((xy[:,0]/10).astype(int),0,W//2-1); r=np.clip(((DEEP-xy[:,1])/10).astype(int),0,H//2-1); xy=xy[q[r,c]!=3]
np.save('g/houses.npy',xy); print('houses',len(xy))
def draw(e,n_,w_,h_,f):
    x0=(e+160)//5; y0=(DEEP-(n_+h_-35))//5; im=np.array(rgb[y0:y0+h_//5,x0:x0+w_//5])[...,::-1].copy()
    for x,y in xy:
        if e<x<e+w_ and n_<y<n_+h_: cv2.circle(im,(int((x-e)/5),int((n_+h_-y)/5)),9,(255,0,255),2)
    cv2.imwrite(f,im)
draw(112000,56000,7000,6000,'ho1.png'); draw(35000,46000,7000,6000,'ho2.png')
