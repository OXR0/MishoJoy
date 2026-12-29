#![cfg_attr(windows, no_std)]
#![cfg_attr(windows, no_main)]
#![cfg_attr(windows, windows_subsystem = "windows")]
const N: usize = 128;
const S: usize = N * 2;
type Image = [u32; N * N];
struct Canvas {
    data: [u32; S * S],
    zoom: f32,
    dx: f32,
    dy: f32,
    a: f32,
    b: f32,
    face: f32,
}
static mut ART: Canvas = BLANK;
static mut DESKTOP: Canvas = BLANK;
const BLANK:Canvas = Canvas {
    data: [0; S * S],
    zoom: 0.,
    dx: 0.,
    dy: 0.,
    a: 0.,
    b: 0.,
    face: 0.,
};
#[cfg_attr(windows, link(name = "msvcrt", kind = "raw-dylib"))]
extern "C" {
    #[cfg(windows)]
    pub fn memcpy(d:*mut u8,s:*const u8,n:usize)->*mut u8;
    pub fn memset(p: *mut u8, v: i32, n: usize) -> *mut u8;
    fn sin(x: f64) -> f64;
    fn cos(x: f64) -> f64;
    fn sqrt(x: f64) -> f64;
}
fn sn(x: f32) -> f32 {
    unsafe { sin(x as _) as _ }
}
fn cs(x: f32) -> f32 {
    unsafe { cos(x as _) as _ }
}
const INK: u32 = 0xff08080b;
const W: u32 = 0xfffffaf1;
const GOLD: u32 = 0xffffc340;
impl Canvas {
    fn dot(&mut self, x: f32, y: f32, r: f32, col: u32) {
        let x = x * self.face;
        let cx = 128. + (self.dx + x * self.a - y * self.b) * self.zoom;
        let cy = 128. + (self.dy + x * self.b + y * self.a) * self.zoom;
        let r = r * self.zoom;
        for j in (cy - r).max(0.) as usize..((cy + r + 1.) as usize).min(S) {
            let d = j as f32 - cy;
            let l = unsafe { sqrt((r * r - d * d).max(0.) as _) as f32 };
            let lo = ((cx - l + 0.5) as usize).min(S);
            let hi = ((cx + l + 0.5) as usize).min(S);
            self.data[j * S + lo..j * S + hi].fill(col);
        }
    }
    fn line(&mut self, x: f32, y: f32, u: f32, v: f32, r: f32, q: f32, c: u32) {
        let n = ((x - u).abs() + (y - v).abs()) as i32 * 2 + 1;
        for i in 0..=n {
            let h = i as f32 / n as f32;
            self.dot(x + (u - x) * h, y + (v - y) * h, r + (q - r) * h, c)
        }
    }

    fn link(&mut self,p:Pt,q:Pt,r:f32,s:f32,c:u32) {
        self.line(p.0,p.1,q.0,q.1,r,s,c);
    }
    fn rig(&mut self,p:Pt,q:Pt,c:u32) {
        self.link(p,q,0.29,0.29,c);
        self.dot(p.0,p.1,0.64,W);
        self.dot(q.0,q.1,0.64,W);
    }
    fn heart(&mut self,x:f32,y:f32,s:f32){
        for f in [-1.,1.] {self.line(x+1.4*f*s,y,x,y+3.2*s,1.85*s,0.35*s,GOLD);}
    }
    fn speech(&mut self, x:f32, y:f32, vol:i32) {
        for i in [0,1,2] {
            let c=[W,INK,W][i];
            let r=[8.,7.,6.1][i];
            self.line(x-10.,y,x+10.,y,r,r,c);
            self.line(x-5.,y+3.,x-7.,y+10.,r-3.,(r-5.9).max(0.2),c);
        }
        for (i,rows) in [[17,27,21,17,17],[15,8,14,8,15],[14,17,17,17,14],[17,17,21,27,17]].iter().enumerate() {
            for (j,row) in rows.iter().enumerate() {
                for k in 0..5 {
                    if row & (1 << (4-k)) !=0 {
                        self.dot(x-11.5+i as f32*6.2+k as f32,y-2.4+j as f32*1.12,0.71,INK);
                    }
                }
            }
        }
        if vol>=0 {
            self.line(x-10.,y+4.,x+10.,y+4.,0.72,0.72,0xffdfddd6);
            self.line(x-10.,y+4.,x-10.+vol as f32*0.20,y+4.,0.72,0.72,GOLD);
        }
    }
    fn render(&mut self,out:&mut Image,a:Anim) {
        if matches!(a.kind,OIIA|TWIRL|BALL|MOUSE|MOTH|BOX|DOT) {
            self.data.fill(0);self.face=a.dir;self.zoom=a.size*2.;
            self.dx=0.;self.dy=0.;self.a=1.;self.b=0.;
            if matches!(a.kind,OIIA|TWIRL) {self.turn(a.kind,a.progress,a.dir,a.orange,a.angle);}
            else if a.kind==BOX {self.carton(a.progress,a.orange,a.gear);}
            else if a.kind==DOT {
                self.dot(0.,0.,6.,0x403c0010);self.dot(0.,0.,4.,0x887b0010);
                self.dot(0.,0.,2.7,0xfff62c43);self.dot(0.,0.,1.23,W);
            }else {self.toy(a.kind,a.progress);}
            self.resolve(out);
            return;
        }
        let Anim{kind:k,progress:u,dir,view,orange,bones,size,vol,angle,aim,gear,..}=a;
        self.data.fill(0);
        self.zoom=size*2.;
        self.face=dir;
        self.a=1.; self.b=0.; self.dx=0.; self.dy=0.;
        let phase=u*TAU;
        let step=sn(phase);
        let lift=cs(phase);
        let running=k==RUN;
        let moving=k==WALK || running || k==DRAG;
        let roll=k==ROLL;
        let paw=matches!(k,LEFT|RIGHT|BOTH);
        let purr=k==PURR;
        let sleep=k==SLEEP || k==DREAM;
        let mut v=view;
        let sit=match k {
            SIT=>smooth(u*2.6), LOAD|GROOM|PET|WATCH|HUG|KNEAD|WAVE|BUBBLES=>1., LEFT|RIGHT|BOTH=>0.68,
            _=>0.
        };
        let curl=match k {
            LIE=>smooth(u*1.4), SLEEP|DREAM=>1., WAKE=>1.-smooth((u-0.1)*2.35), _=>0.
        };
        let bend=match k {
            STRETCH=>sn(u*3.141593).max(0.), WAKE=>sn(((u-0.34)*1.515).clamp(0.,1.)*3.141593),_=>0.
        };
        let fallen=if k==FALL {smooth((u-0.31)*6.)*(1.-smooth((u-0.79)*5.))}else{0.};
        if k==FALL && u<0.4 {
            v=sn(u*TAU*5.);
            self.face=if cs(u*TAU*5.)<0. {-dir}else{dir};
        }
        if purr {
            self.face=if cs(phase)<0. {-dir}else{dir};
            v=sn(phase);
            self.dx=sn(phase*15.)*0.75;
        }
        if paw {v=0.98; self.face=1.;}
        if aim.is_some() {v=0.92;self.face=1.;}
        if k==LOAD || k==SIT || k==GROOM {v=0.48;}
        if matches!(k,PET|WATCH|HUG|KNEAD|WAVE|BUBBLES){v=0.93;}
        if k==FEED {v=0.1;}
        if curl>0.1 {v=0.5;}
        let mut by=if moving {-step.abs()*if running {4.2}else{1.9}}else{0.55*step};
        if k==BOTH {by-=sn(3.141593*u)*5.;}
        if k==FALL {by-=sn(3.141593*(u*2.35).min(1.))*7.;}
        if roll {by=1.5-2.*step.abs();}
        // Premultiplied soft ground shadow, independent of body rotation.
        for i in (1..=18).rev() {
            let m=i as f32/18.;
            let alpha=((1.-m*m)*35.+2.+by*1.7).max(1.) as u32;
            self.line(-11.*m,19.,11.*m,19.,4.7*m,4.7*m,alpha<<24);
        }
        self.dy=by+fallen*1.8;
        let tilt=if k==FALL {dir*3.14159265*fallen} else if k==DIZZY {0.16*sn(phase*4.)} else {angle};
        self.a=cs(tilt); self.b=sn(tilt);
        let side=(1.-v.abs()*0.86).max(0.12);
        let stride=if running{10.}else{5.6};
        let reach=if running{step.abs()*3.}else{0.};
        let mut rump=((-8.-reach)*side+sit*3.,3.5+sit*6.+curl*6.-bend*3.-v*3.);
        let mut neck=((7.+reach)*side-sit*2.,2.+curl*7.+bend*8.-sit*4.+v*3.);
        let mut head=(neck.0+side*(4.+bend*3.),neck.1-9.5+curl*6.+bend*4.);
        if k==FEED{
            let lower=beat(u,0.05,0.26)*(1.-beat(u,0.65,0.81));
            head.0+=4.*lower;
            head.1+=(11.6-2.2*cs(phase*4.))*lower;
            neck.1+=4.1*lower;
        }
        if k==SIT && u>=1. { head.0+=1.25*step;head.1+=0.48*step; }
        if k==PET||k==WATCH{
            head.0=if k==PET {3.4*sn(phase*1.8)}else{view*3.};
            head.1=-8.+if k==PET {1.75*cs(phase*2.)}else{0.66*step};
        }
        if k==LOAD { head.0+=sn(phase)*2.;head.1+=cs(phase)*1.45;}
        if k==MEOW { head.1-=sn(u*3.14159)*2.;}
        if k==DRAG {head.1+=4.;head.0+=2.;}
        if k==DIZZY {head.0+=sn(phase*4.)*2.;}
        if k==FALL && fallen>0. {head.1+=5.*fallen;head.0+=3.*fallen;}
        if roll {rump=(-5.,1.);neck=(5.,1.);head=(5.,-4.);}
        if paw || aim.is_some() {
            rump=(0.,8.);neck=(0.,1.);head=(0.,-9.);
            if let Some((tx,ty))=aim {
                head.0=(tx*0.17).clamp(-3.4,3.4);
                if ty<0. {head.0=if tx<0.{4.}else{-4.};}
            }
        }
        let tuck=sn(u*TAU*0.5).max(0.);
        if k==GROOM {
            head.0+=3.+sn(phase*2.)*1.6;
            head.1+=3.6+1.8*sn(phase*3.);
        }
        if matches!(k,HUG|KNEAD|WAVE|BUBBLES) {
            let bob=if k==KNEAD{2.1*sn(4.*phase)}else{0.65*step};
            let sway=match k{HUG=>1.65*sn(2.*phase),KNEAD=>1.28*cs(phase*4.),WAVE=>-1.45*step,BUBBLES=>if u<0.5{2.}else{-2.},_=>0.};
            head=(sway,-9.7+bob);
            neck=(sway*0.5,0.8+bob*0.4);
        }
        if k==DAISY {
            let lean=beat(u,0.04,0.3)*(1.-beat(u,0.53,0.62));
            let sneeze=beat(u,0.52,0.62)*(1.-beat(u,0.62,0.77));
            head=(8.+lean*2.-6.*sneeze,-7.+lean*5.-3.*sneeze);
            neck.1+=3.*lean;
        }
        if k==STALK {
            rump.0+=sn(phase*4.)*2.*tuck;
            rump.1+=4.5*tuck;
            neck.1+=7.*tuck;
            head.1+=8.*tuck;
            head.0+=3.*tuck;
        }
        if k==POUNCE {head.0+=2.*tuck;head.1+=4.*u;}
        let mut legs=[((0.,0.),(0.,0.),(0.,0.));4];
        for i in 0..4 {
            let fore=i>=2;
            let other=i%2==0;
            let f=if other {-1.}else{1.};
            let base=if fore{neck}else{rump};
            let root=(base.0+f*(1.4+v.abs()*3.5),base.1);
            let timing=if fore==other {1.}else{-1.};
            let spread=if v.abs()>0.5 && fore {1.95}else{1.45};
            let mut foot=(root.0+f*spread,16.1+f*1.2+v*if fore{1.5}else{-1.5});
            if moving {
                foot.0+=timing*step*stride*side;
                foot.1+=timing*step*4.*v-(timing*lift).max(0.)*if running{7.}else{4.};
            }
            if fore {
                foot.0+=bend*11.;
                if k==DRAG && aim.is_none() {foot=(18.+f*3.,11.+f*2.);}
                if paw && aim.is_none() {
                    let open=if k==BOTH {1.}else if (k==LEFT)==other {1.}else{0.};
                    let amt=open*(0.68+0.32*sn(u*3.14159));
                    foot=lerp(foot,(f*18.,-6.-if k==BOTH{2.}else{0.}),amt);
                }
            }else{foot.0+=sit*4.;}
            if k==WAVE && i==3 {
                let w=rush(u);
                foot=lerp(foot,(17.5+3.6*sn(phase*3.),-5.+1.4*cs(phase*3.)),w);
            }
            if k==GROOM && i==3 {foot=(head.0+5.4,head.1+5.+3.4*cs(phase*3.));}
            if k==STALK && fore {foot.0+=3.5*tuck;}
            if k==POUNCE {
                foot.0+=if fore {10.*tuck+6.*u}else{-9.*tuck};
                foot.1-=7.*tuck;
            }
            foot=lerp(foot,(base.0+2.,14.),curl);
            let mut joint=lerp(root,foot,0.55);
            joint.0+=if fore{-1.}else{2.2};
            if let Some((x,y))=aim {
                if fore && points(k,i) {
                    // The end effector is in local units relative to the rounded screen origin.
                    foot=(x,y-self.dy);
                    let middle=lerp(root,foot,0.54);
                    let flex=if k==BOTH||k==DRAG {4.2}else{2.5};
                    joint=(middle.0+f*flex,middle.1+2.5);
                }
            }
            legs[i]=(root,joint,foot);
        }
        let mut tail=[rump;17];
        for i in 1..=16 {
            let s=i as f32/16.;
            let mut x=rump.0-6.*s-8.*sn(s*1.95)+s*s*3.*sn(phase+s);
            let mut y=rump.1-26.*s+2.*s*sn(phase+s*2.);
            if moving {
                x-=if running {11.*s} else {3.*s};
                y+=if running {14.*s}else{5.*s};
            }
            x=mix(x,rump.0-26.*s,sit); y=mix(y,14.5+sn(phase)*s*1.5,sit);
            if k==SIT && u>=1. { y-=s*s*s*5.5*step.max(0.)*step.max(0.); }
            if paw || aim.is_some() {x=rump.0-9.5*s;y=rump.1+10.*s-3.*s*s;}
            if k==FALL {x=mix(x,rump.0-19.*s,fallen);y=mix(y,3.+2.*sn(phase+s),fallen);}
            x=mix(x,-7.-11.*sn(s*4.15),curl);y=mix(y,7.+10.*sn(s*2.45),curl);
            if roll {x=-10.*sn(5.*s);y=11.*cs(5.*s);}
            if k==STALK || k==POUNCE {
                y=mix(y,4.+3.*sn(phase*3.+s),tuck);
                x-=7.*s*tuck;
            }
            tail[i]=(x,y);
        }
        let coat=if orange {0xfff28c32}else{INK};
        let shade=if orange{0xffce601e}else{0xff040406};
        let eye=if orange{0xff331d16}else{GOLD};
        let (hx,hy)=head;
        for border in [true,false] {
            let e=if border {1.25}else{0.};
            let c=if border {W}else{coat};
            for i in 1..=16 {
                let r=2.3-1.31*i as f32/16.;
                self.link(tail[i-1],tail[i],r+e+0.08,r+e,if !border && orange && i%4==0 {shade}else{c});
            }
            if !roll {
                for (i,&(root,joint,foot)) in legs.iter().enumerate() {
                    if aim.is_some() && points(k,i) {continue;}
                    if i>=2 && (matches!(k,HUG|KNEAD) || (k==BUBBLES && (i==3)==(u<0.5))) {continue;}
                    let color=if border||i%2==1 {c}else{shade};
                    self.link(root,joint,4.2+e,3.2+e,color);
                    self.link(joint,foot,3.2+e,2.95+e,color);
                }
                self.link(rump,neck,9.4+e,8.5+e,c);
                self.link(neck,head,7.9+e,8.8+e,c);
            } else { self.dot(0.,0.,15.5+e,c); }
            if !border && orange {
                for i in 0..3 {
                    let q=lerp(rump,neck,0.18+i as f32*0.25);
                    self.line(q.0-1.,q.1-7.,q.0+0.5,q.1-2.2,1.22,0.48,shade);
                }
            }
            for f in [-1.,1.] {
                self.line(hx+f*5.5,hy-3.5,hx+f*8.25,hy-15.+curl*6.,5.35+e,0.78+e,c);
            }
            self.line(hx-2.,hy,hx+2.,hy,9.3+e,9.25+e,c);
        }
        if orange {
            for f in [-1.,0.,1.] {self.line(hx+f*3.,hy-8.,hx+f*2.4,hy-4.8,0.98,0.35,shade);}
        }
        if !roll && v> -0.74 {
            for f in [-1.,1.] {
                if v< -0.22 && f<0. {continue;}
                let x=hx+3.1*(1.-v.abs())+f*4.42+if k==WATCH{view}else{0.};
                let y=hy+1.+v*0.7;
                if sleep || k==GROOM || k==PET || (k==KNEAD && u>0.11 && u<0.92) || (k==HUG&&rush(u)>0.63) || (k==WAVE&&f<0.&&rush(u)>0.68) || (k==DAISY&&u>0.28&&u<0.68) || (k==FEED && u>0.18&&u<0.96) || (k==WATCH && u<0.035) || (k==SIT && u>1.45 && u<1.51) || (k==LIE && u>0.65) || (k==WAKE&&u<0.11) || purr || (k==IDLE&&u<0.04) {
                    self.line(x-1.85,y,x,y-0.8,0.62,0.6,eye);
                    self.line(x,y-0.8,x+1.85,y,0.62,0.62,eye);
                }else if k==DIZZY || fallen>0.6 {
                    for j in [-1.,1.] { self.line(x-1.6,y+j*1.6,x+1.6,y-j*1.6,0.58,0.58,eye); }
                }else{
                    self.dot(x,y,2.48,eye);
                    self.dot(x+if k==LOAD{step*0.48}else{0.},y,1.55,if orange{0xff32190d}else{INK});
                    if orange {self.dot(x+0.5,y-0.75,0.5,W);}
                }
            }
            if k==MEOW {self.dot(hx+1.8,hy+4.,0.9+sn(3.14*u),0xffec9b93);}
        }
        if !roll && v> -0.74 && gear>0 && !bones {
            self.ribbon(head,gear,step);
        }
        if let Some((x,y))=aim {
            for i in 2..4 {
                if !points(k,i){continue;}
                let (root,elbow,pad)=legs[i];
                let c=if i==2{shade}else{coat};
                self.link(elbow,pad,4.0,3.75,W);
                self.link(root,elbow,4.15,3.15,c);
                self.link(elbow,pad,3.15,2.86,c);
            }
            // Both axes use the physical mouse event point including during a drag.
            self.dot(x,y-self.dy,2.6,INK);
            self.dot(x,y-self.dy,1.82,GOLD);
        }
        if k==GROOM {
            let paw=legs[3].2;
            self.link(legs[3].1,paw,3.4,3.6,coat);
            self.dot(paw.0,paw.1,1.55,0xffe99793);
            if cs(phase*3.)>0.1 {self.line(hx+2.,hy+4.,hx+3.5,hy+6.,0.9,0.88,0xffff99a2);}
        }
        if k==WAVE {
            let end=legs[3].2;
            self.pad(end,4.65,coat);
            self.love(u,-1.);
        }
        if k==HUG {self.teddy(u,coat);}
        if k==KNEAD {self.cushion(u,coat);}
        if k==DAISY {self.daisy(u);}
        if k==BUBBLES {self.bubbles(u,coat);}
        if k==DREAM {self.blanket(u);}
        if bones {
            let mint=0xff59dfc5;
            self.rig(rump,neck,GOLD); self.rig(neck,head,GOLD);
            for f in [-1.,1.] {self.rig(head,(hx+f*8.,hy-14.+6.*curl),mint);}
            for (i,&(r,j,p)) in legs.iter().enumerate(){
                let c=if i%2==0{0xfffb8098}else{mint};
                self.rig(r,j,c);self.rig(j,p,c);
            }
            for i in 1..17 {self.rig(tail[i-1],tail[i],0xff9484ea);}
        }
        self.a=1.; self.b=0.; self.dy=0.;
        if k==SLEEP {
            for (x,y,s) in [(12.,-10.+step,4.),(19.,-17.+2.*step,6.)] {
                for (r,c) in [(1.55,W),(0.78,INK)] {
                    self.line(x,y,x+s,y,r,r,c);self.line(x+s,y,x,y+s,r,r,c);
                    self.line(x,y+s,x+s,y+s,r,r,c);
                }
            }
        }
        if k==FEED {self.plate(u);}
        if k==PET {
            self.love(frac(u*1.8),1.);
            self.love(frac(u*1.8+0.5),-1.);
            for f in [-1.,1.] {self.line(hx+5.2*f,hy+4.,hx+7.3*f,hy+3.7,0.9,1.1,0xffff8191);}
        }
        if k==MEOW {let center=self.face*hx.min(11.);self.face=1.;self.speech(center,-30.,vol);}
        if purr {
            for i in 0..3 {
                let mut q=u+i as f32/3.; if q>=1. {q-=1.;}
                self.heart(14.+sn(q*6.)*6.,-17.-17.*q,0.45+0.62*sn(3.14*q));
            }
            for f in [-1.,1.] {
                for i in [0.,3.] {
                    let x=f*(22.+i+step);
                    self.line(x,0.,x+f*1.2,5.,0.52,0.52,0xff85858a);
                    self.line(x+f*1.2,5.,x,10.,0.52,0.52,0xff85858a);
                }
            }
        }
        if k==DIZZY || fallen>0.5 {
            let center=if k==FALL {-6.}else{hx};
            let y=if k==FALL {-24.}else{-30.};
            for (sz,col) in [(1.18,W),(0.61,INK)] {
                for i in 0..108 {
                    let r=i as f32*0.09;
                    let t=phase*4.+i as f32*0.155;
                    self.dot(center+cs(t)*r,y+sn(t)*r*0.37,sz,col);
                }
            }
            for i in [0.,2.0944,4.1888] {
                self.dot(center+cs(phase*3.+i)*11.,y+sn(phase*3.+i)*4.8,1.4,GOLD);
            }
        }
        if k==ROLL && !orange {
            for i in 0..10 {
                let q=angle+i as f32*0.19;
                self.dot(10.8*cs(q),10.8*sn(q),0.85,0xff26262b);
            }
        }

        if a.kind==ROLL && a.aim.is_none() && a.charge.fade>0.005 {self.arc_trail(a.charge);}
        self.resolve(out);
    }
    fn resolve(&self,out:&mut Image){
        for y in 0..N {
            for x in 0..N {
                let mut rb = 0u32;
                let mut g = 0;
                let mut alpha = 0;
                for j in 0..2 {
                    for i in 0..2 {
                        let v = self.data[(2 * y + j) * S + 2 * x + i];
                        rb += v & 0xff00ff;
                        g += (v >> 8) & 255;
                        alpha += v >> 24;
                    }
                }
                out[y * N + x] = ((alpha / 4) << 24)
                    | (((rb >> 16) / 4) << 16)
                    | ((g / 4) << 8)
                    | (rb & 65535) / 4;
            }
        }
    }
}
type Pt=(f32,f32);
include!("tricks.rs");
include!("extras.rs");
include!("joy_moves.rs");
include!("arc_fx.rs");
const TAU:f32=6.2831853;
fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
fn lerp(a:Pt,b:Pt,t:f32)->Pt{(mix(a.0,b.0,t),mix(a.1,b.1,t))}
fn smooth(t:f32)->f32 {let p=t.clamp(0.,1.);p*p*(3.-2.*p)}
const IDLE:usize=0;
const WALK:usize=1;
const RUN:usize=2;
const SIT:usize=3;
const LOAD:usize=4;
const LIE:usize=5;
const SLEEP:usize=6;
const WAKE:usize=7;
const LEFT:usize=8;
const RIGHT:usize=9;
const BOTH:usize=10;
const FALL:usize=11;
const PURR:usize=12;
const STRETCH:usize=13;
const MEOW:usize=14;
const ROLL:usize=15;
const DRAG:usize=16;
const DIZZY:usize=17;
const NAMES:[&str;39]=["Idle","Walk","Run","Sit","Loading","Lie down","Sleep","Wake up","Left paw","Right paw","Both paws","Spin and fall","Purr and turn","Stretch","Meow","Roll","Drag yarn","Dizzy","Tail chase","Oiia spin","Grooming","Stalking","Pouncing","Yarn","Mouse","Butterfly","Explore","Head rubs","Fish time","Peekaboo","Laser","Watching","Teddy hug","Kneading","Paw wave","Bubbles","Flower sniff","Fish dreams","Tiny friend"];
const FRAMES:[usize;18]=[32,16,12,16,24,16,32,16,12,12,12,36,40,24,28,16,16,32];
const MS:[u64;18]=[3100,640,355,720,1480,680,2400,610,305,305,400,1740,1690,1240,940,430,600,2050];
#[derive(Clone,Copy)]
struct Anim {charge:Charge,kind:usize,progress:f32,dir:f32,view:f32,orange:bool,bones:bool,size:f32,vol:i32,angle:f32,aim:Option<Pt>,gear:usize}
fn frame(k:usize,u:f32,orange:bool)->Anim{
    Anim{charge:Charge::default(),kind:k,progress:u,dir:-1.,view:0.25,orange,bones:false,size:1.4,vol:-1,aim:None,gear:selected(),angle:if k==ROLL{TAU*u}else{0.}}
}
#[derive(Default)]
struct Axis {dir:i32,run:i32,rev:i32,last:u64,count:u8,total:i32,start:u64}
impl Axis {
    fn sample(&mut self,d:i32,now:u64)->u8 {
        if now-self.last>320 { *self=Self::default(); }
        if d==0 {return 0;}
        let s=d.signum();
        if s==self.dir || self.dir==0 {
            self.dir=s;self.run+=d.abs(); self.rev=0;self.last=now; return 0;
        }
        self.rev+=d.abs();
        if self.rev<12 {return 0;}
        if now-self.start>950 {self.count=0;self.total=0;self.start=now;}
        if self.run>=12 {
            if self.count==0 {self.start=now;}
            self.count+=1;self.total+=self.run.min(180);
        }
        self.run=self.rev;self.rev=0;self.dir=s;self.last=now;
        if self.count>=3 && (self.total>=230 || self.count>=6) { *self=Self::default();2 }
        else if self.count==3 {1} else {0}
    }
}
struct Motion {
    axes:[Axis;2],direction:f32,view:f32,xsum:i32,speed:f32,phase:f32,
    charge:Charge,sign:f32,heat:f32,left:f32,exhausted:bool,partial:f32,
    event:usize,began:u64,until:u64,idle:u64,prev:usize,sit_at:u64,rest_pose:usize,
}
impl Motion{
    fn new()->Self{Self{axes:Default::default(),direction:1.,view:0.25,xsum:0,speed:0.,phase:0.,charge:Charge::default(),sign:1.,heat:0.,left:0.,exhausted:false,partial:0.,event:0,began:0,until:0,idle:0,prev:IDLE,sit_at:2600,rest_pose:SIT}}
    fn play(&mut self,k:usize,now:u64){
        self.event=k;self.began=now;self.until=now+MS[k];self.idle=now;
    }
    fn tick(&mut self,now:u64,dt:u64,dx:i32,dy:i32,wheel:i32,click:usize,held:usize,drag:bool,loading:bool,volume:bool,orange:bool)->Anim {
        let dtf=dt.min(50) as f32;
        let dist=unsafe{sqrt(dx as f64*dx as f64+dy as f64*dy as f64) as f32};
        let moved=dist>0.;
        let smoothing=dtf/(dtf+30.);
        self.speed=mix(self.speed,dist/dtf.max(1.),smoothing);
        if moved {
            self.xsum=(self.xsum+dx).clamp(-6,6);
            if self.xsum.abs()==6 {self.direction=self.xsum.signum() as f32;}
            self.view=mix(self.view,dy as f32/dist,dtf/(dtf+18.));
            self.phase+=(dist*0.011).min(dtf*(0.0024+self.speed.min(1.8)*0.0008));
            if self.phase>=1. {self.phase-=1.;}
        }
        
        if moved || click!=0 || held!=0 || wheel!=0 || volume || loading {self.idle=now;}
        if moved && matches!(self.prev,SLEEP|LIE) {self.play(WAKE,now);}
        if click!=0 {self.play(click,now);}
        if volume {self.play(MEOW,now);}
        self.heat/=1.+(dt as f32)*0.004;
        if wheel!=0 {
            let ticks=wheel as f32/120.;
            let sign=if wheel<0 {-1.}else{1.};
            if self.sign!=sign {
                self.partial=0.;
                if self.left>0. {self.left=1.-frac(self.left);}
            }
            self.sign=sign;
            self.heat=(self.heat+ticks.abs()).min(12.);
            self.exhausted|=self.heat>=3.15;
            self.partial+=ticks.abs();
            // Queue complete turns, preserving the ongoing angle on high-resolution wheels.
            let turns=self.partial as i32;
            self.partial-=turns as f32;
            self.left+=turns as f32;
            if self.left<=0. && self.partial>0. {self.left=1.;self.partial=0.;}
            if self.left>=4. {self.left=3.+frac(self.left);}
            self.until=0;
        }
        if self.left>0. {
            self.left=(self.left-dtf*0.001*(1.65+self.heat*1.35).min(10.)).max(0.);
            self.idle=now;
            if self.left==0. && self.exhausted {self.play(DIZZY,now);self.exhausted=false;}
        }
        if held==0 && click==0 && !drag && self.left==0. && !(self.event==FALL && now<self.until) {
            let kind=self.axes[0].sample(dx,now).max(self.axes[1].sample(dy,now));
            if kind==2 {self.play(FALL,now);}
            else if kind==1 && now>=self.until {self.play(PURR,now);}
        }else{self.axes=Default::default();}
        let q=now-self.idle;
        let (k,u)=if drag {(DRAG,self.phase)}
        else if self.left>0. {(ROLL,frac(self.left))}
        else if now<self.until {(self.event,(now-self.began) as f32/MS[self.event] as f32)}
        else if held!=0 {(held,0.5)}
        else if loading {(LOAD,cycle(now,LOAD))}
        else if moved || (q<75 && self.speed>0.018) {(if self.speed>if self.prev==RUN{0.48}else{0.75}{RUN}else{WALK},self.phase)}
        // Elapsed idle time can change posture, but never initiates a nap.
        else if q>=self.sit_at && self.rest_pose==WATCH {(WATCH,(q%3300)as f32/3300.)}
        else if q>=self.sit_at && self.rest_pose==SIT {
            // The first cycle folds the legs. Later cycles keep the seated pose
            // and animate breathing and tail movement without restarting the sit.
            let t=q-self.sit_at;
            let period=1900+self.sit_at%850;
            (SIT,if t<MS[SIT]{t as f32/MS[SIT]as f32}else{1.+((t-MS[SIT])%period)as f32/period as f32})
        }
        else {(IDLE,cycle(now,IDLE))};
        self.prev=k;
        let mut a=frame(k,u,orange);
        a.dir=self.direction;
        a.view=if matches!(k,WALK|RUN|DRAG){self.view}else{0.25};
        if k==ROLL {
            a.angle=-self.sign*TAU*u;
            self.charge.spin(dtf,now,self.heat,self.sign,self.left);
            a.charge=self.charge;
        }
        a
    }
}
fn points(k:usize,i:usize)->bool {
    i>=2 && (k==BOTH || k==DRAG || (i==2 && k==LEFT) || (i==3 && k==RIGHT))
}
fn frac(x:f32)->f32{x-(x as i32) as f32}
fn cycle(t:u64,k:usize)->f32{(t%MS[k])as f32/MS[k]as f32}
#[cfg(windows)]
mod win {
    use super::*;
    type H = isize;
    #[repr(C)]
    #[derive(Copy, Clone, Default)]
    struct P {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    struct Msg {
        hw: H,
        id: u32,
        w: usize,
        l: H,
        time: u32,
        pt: P,
        private: u32,
    }
    #[link(name = "user32", kind = "raw-dylib")]
    extern "system" {
        fn CreateIconFromResourceEx(p:*const u8,n:u32,icon:i32,version:u32,x:i32,y:i32,flags:u32)->H;
        fn SetSystemCursor(c:H,id:u32)->i32;
        fn SystemParametersInfoW(a:u32,b:u32,c:H,d:u32)->i32;
        fn CreateWindowExW(
            ex: u32,
            cls: *const u16,
            title: H,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: H,
            menu: H,
            inst: H,
            arg: H,
        ) -> H;
        fn ShowWindow(h: H, mode: i32) -> i32;
        fn GetCursorPos(p: *mut P) -> i32;
        fn GetSystemMetrics(n: i32) -> i32;
        fn SetProcessDPIAware() -> i32;
        fn SetProcessDpiAwarenessContext(ctx:H)->i32;
        fn PostThreadMessageW(id:u32,msg:u32,w:usize,l:H)->i32;
        fn GetMessageW(m:*mut Msg,hw:H,min:u32,max:u32)->i32;
        fn SetWindowPos(h:H,z:H,x:i32,y:i32,w:i32,he:i32,flags:u32)->i32;
        fn UpdateLayeredWindow(
            h: H,
            dc: H,
            pos: &P,
            size: &P,
            src: H,
            origin: &P,
            key: u32,
            blend: &u32,
            flags: u32,
        ) -> i32;
        fn RegisterHotKey(h: H, id: i32, mods: u32, key: u32) -> i32;
        fn PeekMessageW(m: *mut Msg, h: H, min: u32, max: u32, remove: u32) -> i32;
        fn DispatchMessageW(m: &Msg) -> H;
        fn MsgWaitForMultipleObjects(n: u32, p: H, all: i32, timeout: u32, mask: u32) -> u32;
        fn SetWindowsHookExW(
            kind: i32,
            cb: unsafe extern "system" fn(i32, usize, H) -> H,
            inst: H,
            thread: u32,
        ) -> H;
        fn CallNextHookEx(h: H, code: i32, w: usize, l: H) -> H;
        fn GetAsyncKeyState(k: i32) -> i16;
        fn MessageBoxW(h: H, s: *const u16, title: H, flags: u32) -> i32;
    }
    #[link(name = "gdi32", kind = "raw-dylib")]
    extern "system" {
        fn GetDeviceCaps(dc:H,n:i32)->i32;
        fn CreateCompatibleDC(h: H) -> H;
        fn CreateDIBSection(
            h: H,
            info: *const i32,
            usage: u32,
            bits: *mut *mut Image,
            file: H,
            offset: u32,
        ) -> H;
        fn SelectObject(dc: H, obj: H) -> H;
    }
    #[link(name = "kernel32", kind = "raw-dylib")]
    extern "system" {
        
        fn GetModuleHandleW(name: H) -> H;
        fn CreateThread(attr:H,stack:usize,start:unsafe extern "system" fn(usize)->u32,arg:usize,flags:u32,id:*mut u32)->H;
        fn GetCurrentThreadId()->u32;
        fn CreateWaitableTimerExW(attr:H,name:H,flags:u32,access:u32)->H;
        fn SetWaitableTimer(h:H,due:&i64,interval:i32,cb:H,arg:H,wake:i32)->i32;
        fn QueryPerformanceCounter(v: *mut u64) -> i32;
        fn QueryPerformanceFrequency(v: *mut u64) -> i32;
        fn ExitProcess(code: u32) -> !;
        fn CreateMutexW(attr: H, own: i32, name: *const u16) -> H;
        fn GetLastError() -> u32;
    }
    #[panic_handler]
    fn panic(_: &core::panic::PanicInfo) -> ! {
        unsafe { if CUSTOM.load(Relaxed) {SystemParametersInfoW(0x57,0,0,0);} ExitProcess(2) }
    }
    #[no_mangle]
    pub static _fltused: i32 = 0;
    #[link(name = "winmm", kind = "raw-dylib")]
    extern "system" {
        fn timeBeginPeriod(ms:u32)->u32;
        fn timeEndPeriod(ms:u32)->u32;
        fn PlaySoundW(data: *const u8, instance: H, flags: u32) -> i32;
    }
    static mut SOUND: [u8; 8044] = [0; 8044];
    unsafe fn prepare_sound() {
        let data = &mut *(&raw mut SOUND);
        data[..44].copy_from_slice(b"RIFF\x64\x1f\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\x80\x3e\0\0\x01\0\x08\0data\x40\x1f\0\0");
        let mut phi = 0.;
        for i in 0..8000 {
            let t = i as f32 / 8000.;
            let freq = 430. + 245. * sn(3.55 * t) + 9. * sn(t * 39.);
            phi += freq * 6.283185 / 16000.;
            let env = (t * 10.).min(1.) * (1. - t * t);
            data[44 + i] = (128.
                + env
                    * (48. * sn(phi) + 22. * sn(phi * 2.) + 13. * sn(phi * 3.) + 6. * sn(phi * 4.)))
                as u8;
        }
    }
    unsafe fn meow() {
        PlaySoundW((&raw const SOUND).cast(), 0, 7);
    }
    // The mouse callback never renders, touches GDI or waits on the animation thread.
    include!("lively_play.rs");
    include!("lively_tab.rs");
    include!("lively_room.rs");
    static MAIN:AtomicUsize=AtomicUsize::new(0);
    static SLEEPING:AtomicBool=AtomicBool::new(false);
    static STATE:AtomicUsize=AtomicUsize::new(0);
    static DEMO:AtomicUsize=AtomicUsize::new(0);
    static LAB:AtomicBool=AtomicBool::new(false);
    static VOL:AtomicUsize=AtomicUsize::new(0);
    const PRESS:u32=0x8041;
    const SCROLL:u32=0x8042;
    const WAKE_EVENT:u32=0x8043;
    const COMMAND:u32=0x8044;
    const STUDIO:u32=0x8045;
    const FAILED:u32=0x8046;
    fn pack(p:P)->H {((p.y as H)<<32)|(p.x as u32 as H)}
    fn unpack(v:H)->P {P{x:v as i32,y:(v>>32) as i32}}
    unsafe fn notify(msg:u32,w:usize,l:H) {
        PostThreadMessageW(MAIN.load(Relaxed) as u32,msg,w,l);
    }
    unsafe extern "system" fn mouse(code:i32,w:usize,l:H)->H {
        if code==0 {
            match w {
                0x200=>if SLEEPING.swap(false,Relaxed) {notify(WAKE_EVENT,0,0);},
                0x20a|0x20e=>notify(SCROLL,0,(*((l as *const i32).add(2))>>16)as H),
                0x201|0x204|0x207=>{
                    let kind=if w==0x201{LEFT}else if w==0x204{RIGHT}else{BOTH};
                    notify(PRESS,kind,pack(*(l as *const P)));
                }
                _=>()
            }
        }
        CallNextHookEx(0,code,w,l)
    }
    unsafe extern "system" fn listen(inst:usize)->u32 {
        if SetWindowsHookExW(14,mouse,inst as H,0)==0 {notify(FAILED,0,0);return 1;}
        let mut m:Msg=core::mem::zeroed();
        while GetMessageW(&mut m,0,0,0)>0 {DispatchMessageW(&m);}
        0
    }
    // Physical pixel coordinates, including negative origins on a second monitor.
    fn pose_at(a:&mut Anim,center:Pt,target:P,bounds:Rect)->P{
        let z=a.size;
        let mut x=(center.0-target.x as f32)/z;
        let mut y=(center.1-target.y as f32)/z;
        let d=unsafe{sqrt((x*x+y*y)as f64)as f32};
        if d<2. {x=if a.kind==LEFT {16.}else{-16.};y= -14.;}
        else {
            let f=d.clamp(20.,25.)/d;x*=f;y*=f;
        }
        if y>0. && x.abs()<14. {x=if a.kind==LEFT{16.}else{-16.};y=y.min(18.);}
        let cx=(target.x as f32+x*z).clamp(bounds.x as f32+19.*z,bounds.r as f32-19.*z);
        let cy=(target.y as f32+y*z).clamp(bounds.y as f32+25.*z,bounds.b as f32-20.*z);
        let body=P{x:nearest(cx),y:nearest(cy)};
        a.aim=Some(((target.x-body.x)as f32/z,(target.y-body.y)as f32/z));
        a.angle=0.;
        body
    }
    fn nearest(x:f32)->i32 {if x<0.{(x-0.5)as i32}else{(x+0.5)as i32}}
    #[repr(C)] #[derive(Default,Copy,Clone)]
    struct Rect {x:i32,y:i32,r:i32,b:i32}
    #[repr(C)]
    struct WC {style:u32,proc:unsafe extern "system" fn(H,u32,usize,H)->H,ce:i32,we:i32,inst:H,icon:H,cursor:H,bg:H,menu:H,name:*const u16}
    #[repr(C)]
    struct CI{size:u32,flags:u32,cursor:H,p:P}
    #[link(name="user32",kind="raw-dylib")]
    extern "system" {
        fn RegisterClassW(w:&WC)->u16;
        fn GetCursorInfo(c:*mut CI)->i32;
        fn LoadCursorW(inst:H,id:H)->H;
        fn DefWindowProcW(h:H,msg:u32,w:usize,l:H)->H;
        fn AdjustWindowRect(r:*mut Rect,style:u32,menu:i32)->i32;
        fn GetDC(h:H)->H;
        fn ReleaseDC(h:H,dc:H)->i32;
        fn DrawTextW(dc:H,text:*const u16,n:i32,r:*mut Rect,flags:u32)->i32;
        fn SetCapture(h:H)->H;
        fn ReleaseCapture()->i32;
        fn GetCapture()->H;
        fn IsIconic(h:H)->i32;
        fn SetForegroundWindow(h:H)->i32;
        fn GetForegroundWindow()->H;
        fn ScreenToClient(h:H,p:*mut P)->i32;
        fn GetClientRect(h:H,r:*mut Rect)->i32;
        fn DestroyWindow(h:H)->i32;
    }
    #[link(name="gdi32",kind="raw-dylib")]
    extern "system" {
        fn CreateFontW(height:i32,w:i32,e:i32,o:i32,weight:i32,it:u32,ul:u32,strike:u32,charset:u32,a:u32,b:u32,quality:u32,family:u32,name:*const u16)->H;
        fn GetStockObject(i:i32)->H;
        fn SetDCBrushColor(dc:H,c:u32)->u32;
        fn SetTextColor(dc:H,c:u32)->u32;
        fn SetBkMode(dc:H,b:i32)->i32;
        fn RoundRect(dc:H,x:i32,y:i32,r:i32,b:i32,w:i32,h:i32)->i32;
        fn StretchBlt(dc:H,x:i32,y:i32,w:i32,h:i32,s:H,a:i32,b:i32,u:i32,v:i32,op:u32)->i32;
        fn DeleteDC(dc:H)->i32;
        fn DeleteObject(obj:H)->i32;
        fn GdiFlush()->i32;
    }
    fn ramp(a:u32,b:u32,t:u32)->u32{
        let inv=256-t;
        let rb=((a&0x00ff00ff)*inv+(b&0x00ff00ff)*t)>>8;
        let ag=(a>>8&0x00ff00ff)*inv+(b>>8&0x00ff00ff)*t;
        (rb&0x00ff00ff)|(ag&0xff00ff00)
    }
    const WIDTH:i32=760;
    const HEIGHT:i32=620;
    const PAPER:u32=0xf8f8f5;
    const WHITE:u32=0xffffff;
    const BLACK:u32=0x16171a;
    const MUTED:u32=0x565b61;
    const YELLOW:u32=0xffc139;
    const LIGHT:u32=0xe8e9e6;
    fn bgr(c:u32)->u32{(c&255)<<16 | c&0xff00 | (c>>16)&255}
    fn wide<const L:usize>(s:&str)->[u16;L]{
        let mut b=[0u16;L];for (p,c) in b.iter_mut().take(L-1).zip(s.encode_utf16()){*p=c;}b
    }
    unsafe fn fail(s:&str)->! {if CUSTOM.load(Relaxed) {cursor(2,true);}MessageBoxW(0,wide::<200>(s).as_ptr(),0,48);ExitProcess(1)}
    struct Surface{dc:H,bmp:H,raw:*mut Image}
    impl Surface{
        unsafe fn new(w:i32,h:i32)->Self{
            let dc=CreateCompatibleDC(0);
            let mut raw=core::ptr::null_mut();
            let bmi=[40,w,-h,0x200001,0,0,0,0,0,0,0];
            let bmp=CreateDIBSection(dc,bmi.as_ptr(),0,&mut raw,0,0);
            if dc==0||bmp==0||raw.is_null()||SelectObject(dc,bmp)==0{fail("Cannot draw Misho.") }
            SelectObject(dc,GetStockObject(18));SelectObject(dc,GetStockObject(8));
            SetBkMode(dc,1);
            Self{dc,bmp,raw}
        }
        unsafe fn free(&self){DeleteDC(self.dc);DeleteObject(self.bmp);}
        unsafe fn render(&self,a:Anim){(&mut *(&raw mut ART)).render(&mut *self.raw,a);}
    }
    static mut CLOSE:bool=false;
    unsafe extern "system" fn proc(h:H,m:u32,w:usize,l:H)->H{
        match m {16=>{CLOSE=true;0},20=>1,_=>DefWindowProcW(h,m,w,l)}
    }
    const KEYS:[&str;12]=["Move","Left click","Right click","Middle click","Drag yarn","Load","Scroll","Volume","Shake gently","Shake hard","Rest","Orange cat"];
    const ACTIONS:[usize;12]=[RUN,LEFT,RIGHT,BOTH,DRAG,LOAD,ROLL,MEOW,PURR,FALL,SLEEP,IDLE];
    struct Panel {
        h:H,back:Surface,tile:Surface,fonts:[H;4],tab:usize,sel:usize,detail:bool,
        play:bool,speed:usize,dir:usize,bones:bool,at:f32,prev:u64,
        ball:Pt,vel:Pt,thing:i32,offset:Pt,files:[P;2],copies:usize,chosen:usize,menu:P,
        card:i32,origin:P,indicator:usize,mouse_until:u64,over_menu:bool,down_at:u64,volume:i32,show_vol:u64,hover:P,last_kind:usize,
        room:Room,override_k:usize,since:u64,until:u64,click_time:u64,click_file:usize,
    }
    unsafe fn register(inst:H){
        let name=wide::<20>("MishoStudio");
        let wc=WC{style:8,proc,ce:0,we:0,inst,icon:0,cursor:LoadCursorW(0,32512),bg:0,menu:0,name:name.as_ptr()};
        if RegisterClassW(&wc)==0 {fail("Cannot prepare the animation viewer.")}
    }
    fn within(p:P,x:i32,y:i32,w:i32,h:i32)->bool {p.x>=x&&p.x<x+w&&p.y>=y&&p.y<y+h}
    fn numbers(buf:&mut [u8;48],prefix:&str,n:usize,m:usize)->usize{
        let mut pos=0;
        for b in prefix.bytes() {buf[pos]=b;pos+=1;}
        for (i,v) in [n,m].iter().enumerate(){
            if i==1 {if m==0{break;} buf[pos..pos+4].copy_from_slice(b" of ");pos+=4;}
            if *v>=100{buf[pos]=b'1';pos+=1;}
            if *v>=10 {buf[pos]=48+((*v/10)%10)as u8;pos+=1;}
            buf[pos]=48+(*v%10)as u8;pos+=1;
        }pos
    }
    impl Panel {
        unsafe fn new(inst:H)->Self{
            let style=0x00ca0000;
            let mut r=Rect{x:0,y:0,r:WIDTH,b:HEIGHT};
            AdjustWindowRect(&mut r,style,0);
            let sw=GetSystemMetrics(0);let sh=GetSystemMetrics(1);
            let z=((sh-90)as f32/HEIGHT as f32).min((sw-30)as f32/WIDTH as f32).min(1.);
            let w=(WIDTH as f32*z)as i32+r.r-r.x-WIDTH;
            let h=(HEIGHT as f32*z)as i32+r.b-r.y-HEIGHT;
            let win=CreateWindowExW(0,wide::<20>("MishoStudio").as_ptr(),wide::<60>("Misho   /   Cat cursor").as_ptr() as H,style,(sw-w)/2,(sh-h)/2,w,h,0,0,inst,0);
            if win==0 {fail("Cannot open Misho Studio.")}
            let mut fonts=[0;4];
            for (i,(size,weight)) in [(14,400),(15,600),(23,700),(13,600)].iter().enumerate(){
                fonts[i]=CreateFontW(-*size,0,0,0,*weight,0,0,0,1,0,0,5,0,wide::<20>("Segoe UI").as_ptr());
            }
            Self{h:win,back:Surface::new(WIDTH,HEIGHT),tile:Surface::new(128,128),fonts,tab:3,sel:WALK,detail:false,play:true,speed:2,dir:6,bones:false,at:0.,prev:0,
                ball:(532.,272.),vel:(0.,0.),thing:0,offset:(0.,0.),files:[P{x:667,y:116},P{x:100,y:122}],copies:1,chosen:0,menu:P::default(),card:0,origin:P{x:235,y:158},indicator:0,mouse_until:0,over_menu:false,
                down_at:0,volume:52,show_vol:0,hover:P{x:-1,y:-1},last_kind:0,room:Room::new(),override_k:0,since:0,until:0,click_time:0,click_file:3}
        }
        unsafe fn close(&self){DestroyWindow(self.h);self.back.free();self.tile.free();for f in self.fonts{DeleteObject(f);}}
        unsafe fn point(&self,mut p:P)->P {
            ScreenToClient(self.h,&mut p);
            let mut r=Rect::default();GetClientRect(self.h,&mut r);
            P{x:p.x*WIDTH/r.r.max(1),y:p.y*HEIGHT/r.b.max(1)}
        }
        unsafe fn rect(&self,x:i32,y:i32,w:i32,h:i32,r:i32,c:u32){
            SetDCBrushColor(self.back.dc,bgr(c));RoundRect(self.back.dc,x,y,x+w+1,y+h+1,r*2,r*2);
        }
        unsafe fn label(&self,s:&str,x:i32,y:i32,w:i32,h:i32,f:usize,c:u32,center:bool){
            let mut rc=Rect{x,y,r:x+w,b:y+h};let dc=self.back.dc;
            SelectObject(dc,self.fonts[f]);SetTextColor(dc,bgr(c));
            DrawTextW(dc,wide::<144>(s).as_ptr(),-1,&mut rc,0x824|center as u32);
        }
        unsafe fn button(&self,s:&str,x:i32,y:i32,w:i32,h:i32,on:bool){
            let over=within(self.hover,x,y,w,h);
            self.rect(x,y,w,h,h/2,if on{YELLOW}else if over{0xffe6ae}else{WHITE});
            self.label(s,x,y,w,h,1,BLACK,true);
        }
        unsafe fn sprite(&self,x:i32,y:i32,w:i32,mut a:Anim){
            a.size=if a.kind==MEOW{1.51}else{1.61};
            GdiFlush();self.tile.render(a);
            let src=&*self.tile.raw;
            let dst=self.back.raw as *mut u32;
            let step=128*256/w;
            for j in 0..w {
                let yy=y-w/2+j;
                if yy<0 || yy>=HEIGHT{continue;}
                let v=(j*step+step/2-128).clamp(0,32511) as usize;
                let off=(v>>8)*128;
                for i in 0..w {
                    let xx=x-w/2+i;
                    if xx<0 || xx>=WIDTH{continue;}
                    let u=(i*step+step/2-128).clamp(0,32511) as usize;
                    let n=off+(u>>8);
                    let (a,b,c,d)=(src[n],src[n+1],src[n+128],src[n+129]);
                    if (a|b|c|d)==0 {continue;}
                    let px=ramp(ramp(a,b,u as u32&255),ramp(c,d,u as u32&255),v as u32&255);
                    let back=dst.add((yy*WIDTH+xx)as usize);
                    *back=px.wrapping_add(ramp(*back,0,px>>24));
                }
            }
        }
        unsafe fn draw(&mut self,now:u64,orange:bool,sound:bool,paused:bool,kind:usize){
            let dt=(now-self.prev).min(65) as f32;self.prev=now;
            self.rect(0,0,WIDTH,HEIGHT,0,PAPER);
            self.sprite(36,33,49,frame(IDLE,0.34,orange));
            self.label("Misho",65,13,92,37,2,BLACK,false);
            self.rect(142,12,598,40,20,LIGHT);
            self.button("Tricks",146,16,82,32,self.tab==4);
            self.button("Cat Room",232,16,122,32,self.tab==3);
            for (i,s) in ["Playground","Sprite sheet","Mechanism"].iter().enumerate(){
                let x=358+126*i as i32;
                if self.tab==i {self.rect(x,16,122,32,16,WHITE);}
                self.label(s,x,16,122,32,1,if self.tab==i{BLACK}else{MUTED},true);
            }
            self.rect(0,63,WIDTH,1,0,LIGHT);
            match self.tab {
                0=>self.playground(now,dt,kind,orange),
                1=>self.sheet(now,orange),
                3=>self.cat_room(now,dt,orange),
                4=>self.tricks(now,orange),
                _=>self.studio(dt,orange)
            }
            self.rect(0,567,WIDTH,1,0,LIGHT);
            let auto=AUTOPLAY.load(Relaxed);
            self.button(if auto{"Roam on"}else{"Roam off"},16,576,116,32,auto);
            self.button("Surprise me",140,576,122,32,false);
            self.button(if orange{"Black cat"}else{"Orange cat"},270,576,112,32,false);
            self.button(if sound{"Sound on"}else{"Sound off"},390,576,108,32,sound);
            self.button("Size",506,576,70,32,false);
            self.button(if paused{"Resume"}else{"Pause"},584,576,88,32,paused);
            self.button("Quit",680,576,60,32,false);
        }
        unsafe fn present(&self){
            let dc=GetDC(self.h);let mut r=Rect::default();GetClientRect(self.h,&mut r);
            StretchBlt(dc,0,0,r.r,r.b,self.back.dc,0,0,WIDTH,HEIGHT,0xcc0020);
            ReleaseDC(self.h,dc);
        }

        unsafe fn playground(&mut self,now:u64,dt:f32,k:usize,orange:bool) {
            self.last_kind=k;
            self.rect(16,78,728,278,19,0xececea);
            self.label("Drag the yarn or right-click a file. Close this window to keep just the cat.",34,86,570,25,0,MUTED,false);
            self.label(NAMES[k],34,314,166,29,1,BLACK,false);
            self.button("Reset",645,314,82,29,false);
            if self.thing!=1 {
                let dt=dt*0.001;
                self.ball.0+=self.vel.0*dt;self.ball.1+=self.vel.1*dt;
                if self.ball.0<47.||self.ball.0>706. {self.vel.0*= -0.78;}
                if self.ball.1<131.||self.ball.1>297. {self.vel.1*= -0.78;}
                self.ball.0=self.ball.0.clamp(47.,706.);self.ball.1=self.ball.1.clamp(131.,297.);
                self.vel.0*=1.-dt*2.1;self.vel.1*=1.-dt*2.1;
            }
            let x=self.ball.0 as i32;let y=self.ball.1 as i32;
            self.rect(x-19,y+17,43,5,3,0xdedfd9);
            for i in 0..45 {self.rect(x+i,y+16+(sn(i as f32*0.19)*3.)as i32,3,3,1,0xe7aa26);}
            self.rect(x-20,y-20,40,40,20,0xe2a624);
            for i in -3..=3 {
                for j in -18..=18 {
                    let h=i*5+(cs(j as f32*0.084)*5.)as i32-3;
                    if (h+j/4)*(h+j/4)+j*j<360 {self.rect(x+j,y+h+j/4,2,2,1,0xffcf5c);}
                }
            }
            for i in 0..self.copies {
                let p=self.files[i];let x=p.x;let y=p.y;
                self.rect(x-17,y-21,36,44,3,0xd2d4d0);self.rect(x-16,y-20,34,42,3,WHITE);
                for j in 0..3{self.rect(x-10,y-12+j*4,21,2,1,LIGHT);}
                self.label("TXT",x-17,y,34,19,3,MUTED,true);
                let on=self.chosen==i;
                if on {self.rect(x-53,y+25,108,21,5,0x3468c7);}
                self.label(if i==0{"meow.txt"}else{"meow copy.txt"},x-58,y+24,116,22,0,if on{WHITE}else{BLACK},true);
            }
            if self.card!=0 {
                let x=self.origin.x;let y=self.origin.y;
                self.rect(x-3,y,292,161,12,0xd8d8d5);self.rect(x,y,286,156,11,WHITE);
                self.rect(x+13,y+12,13,13,7,0xf2685c);
                self.rect(x+32,y+12,13,13,7,0xf9be32);self.rect(x+51,y+12,13,13,7,0x45be6a);
                self.label(if self.card==1 {if self.chosen==0 {"meow.txt"}else{"meow copy.txt"}}else{"File info"},x+35,y,248,36,1,BLACK,true);
                self.rect(x,y+36,285,1,0,LIGHT);
                for (i,s) in (if self.card==1 {["meow   meow   meow","To do","1.  Nap","2.  Catch the yarn","3.  Nap again"]}else{["Kind     Plain text document","Size      62 bytes","Where   Misho Playground","",""]}).iter().enumerate(){
                    self.label(s,x+18,y+39+i as i32*22,252,22,0,BLACK,false);
                }
            }
            if self.menu.x!=0 {
                let p=self.menu; self.rect(p.x-2,p.y-2,160,172,10,0xd7d8d4);self.rect(p.x,p.y,156,167,9,WHITE);
                for (i,s) in ["Open","Get info","Duplicate","Open with         >","Quick look","Move to trash"].iter().enumerate(){
                    let y=p.y+i as i32*27+3;
                    if within(self.hover,p.x,y,156,27){self.rect(p.x+4,y,148,27,6,0xffdf95);}
                    self.label(s,p.x+14,y,132,27,0,BLACK,false);
                }
            }
            if self.over_menu && self.menu.x!=0{
                let mx=if self.menu.x>390 {self.menu.x-137}else{self.menu.x+156};
                self.rect(mx,self.menu.y+82,137,34,7,WHITE);
                self.label("Text editor",mx,self.menu.y+82,137,34,0,BLACK,true);
            }
            if !within(self.hover,0,0,WIDTH,HEIGHT) {
                self.sprite(352,215,125,frame(IDLE,cycle(now,IDLE),orange));
            }else if within(self.hover,23,84,707,260) && self.menu.x==0 {
                let x=(self.hover.x+44).min(697);
                let y=(self.hover.y+42).min(310);
                self.rect(x,y,34,38,17,0x7d7e7d);self.rect(x+8,y+5,18,27,9,WHITE);self.rect(x+9,y+6,16,25,8,0x7d7e7d);
                let show=now<self.mouse_until;
                let green=0x4bec92;
                self.rect(x+15,y+8,4,9,2,if show&&matches!(self.indicator,BOTH|ROLL){green}else{WHITE});
                if show && matches!(self.indicator,LEFT|RIGHT|DRAG){
                    self.rect(x+if self.indicator==RIGHT{20}else{9},y+7,6,10,3,green);
                }
            }
            if now<self.show_vol {
                self.rect(44,128,24,153,12,WHITE);
                let h=self.volume*136/100;self.rect(47,272-h,18,h.max(2),8,YELLOW);
            }
            for i in 0..12 {
                let x=23+(i%6)as i32*120;let y=362+(i/6)as i32*99;
                let act=ACTIONS[i];
                let active=i!=11 && (k==act || (i==0&&k==WALK) || (i==9&&k==DIZZY));
                if within(self.hover,x,y,113,95){self.rect(x,y,113,95,14,WHITE);}
                if active {self.rect(x+26,y+48,62,13,7,YELLOW);}
                let u=if active || within(self.hover,x,y,113,95){cycle(now,act)}else{0.39};
                self.sprite(x+56,y+39,82,frame(act,u,if i==11{!orange}else{orange}));
                self.label(if i==11&&orange{"Black cat"}else{KEYS[i]},x,y+69,113,20,0,BLACK,true);
            }
        }
        unsafe fn sheet(&self,now:u64,orange:bool){
            if !self.detail {
                for i in 0..16 {
                    let x=18+364*(i%2)as i32;let y=74+61*(i/2)as i32;
                    let over=within(self.hover,x,y,357,56);
                    self.rect(x,y,357,56,11,if over{0xffe8ac}else{WHITE});
                    self.label(NAMES[i],x+11,y,110,56,3,BLACK,false);
                    for j in 0..4 {
                        let q=if j==0{cycle(now,i)}else{j as f32/4.};
                        self.sprite(x+147+j*56,y+29,56,frame(i,q,orange));
                    }
                }
            }else{
                self.label(NAMES[self.sel],24,72,190,36,2,BLACK,false);
                self.button("Mechanism",449,74,132,34,false);
                self.button("All animations",590,74,146,34,false);
                let n=FRAMES[self.sel];
                let cols=if n<=16{4}else if n<=24{6}else{8};
                let w=720/cols;let h=440/((n as i32+cols-1)/cols);
                for i in 0..n {
                    let x=20+w*(i as i32%cols);let y=116+h*(i as i32/cols);
                    let on=i==(cycle(now,self.sel)*n as f32)as usize;
                    self.rect(x,y,w-5,h-5,12,if on{0xffe5a2}else{WHITE});
                    self.sprite(x+w/2,y+h/2,w.min(h)-3,frame(self.sel,i as f32/n as f32,orange));
                }
            }
        }
        unsafe fn studio(&mut self,dt:f32,orange:bool){
            if self.play {self.at=frac(self.at+dt*[0.25,0.5,1.][self.speed]/MS[self.sel]as f32);}
            self.rect(20,76,720,222,18,0xededeb);
            let n=FRAMES[self.sel];let i=((self.at*n as f32+0.00001)as usize).min(n-1);
            let mut a=frame(self.sel,i as f32/n as f32,orange);
            a.dir=if self.dir%3==0{-1.}else{1.};
            a.view=[-0.63,-1.,-0.63,0.,0.35,0.,0.63,1.,0.63][self.dir];a.bones=self.bones;
            self.sprite(380,if a.kind==MEOW || a.kind==PURR {210}else{194},252,a);
            self.label(NAMES[self.sel],39,86,209,31,2,BLACK,false);
            let mut num=[0;48];let len=numbers(&mut num,"Frame ",i+1,n);
            self.label(core::str::from_utf8_unchecked(&num[..len]),40,117,185,24,0,MUTED,false);
            self.button(if self.bones{"Hide bones"}else{"Show bones"},594,91,128,33,self.bones);
            for n in 0..16 {
                let (x,y,w)=choice(n);
                self.button(NAMES[n],x,y,w,34,self.sel==n);
            }
            for (j,s) in ["↖","↑","↗","←","•","→","↙","↓","↘"].iter().enumerate(){
                self.button(s,24+(j%3)as i32*40,438+(j/3)as i32*40,35,35,j==self.dir);
            }
            self.button("<",180,442,51,37,false);
            self.button(if self.play{"Pause"}else{"Play"},239,442,86,37,false);
            self.button(">",333,442,51,37,false);
            for (j,s) in ["0.25x","0.5x","1x"].iter().enumerate(){self.button(s,485+84*j as i32,442,78,37,j==self.speed);}
            self.rect(186,516,537,6,3,0xd8dad7);
            let length=(536.*i as f32/(n-1) as f32)as i32;
            self.rect(186,516,length,6,3,YELLOW);self.rect(178+length,510,18,18,9,BLACK);
        }

        fn demo(&mut self,k:usize,now:u64){
            self.override_k=k;self.since=now;
            self.until=now+if matches!(k,LEFT|RIGHT|BOTH){720}else{MS[k].max(1250)};
            if k==MEOW {self.show_vol=now+1300;self.volume=(self.volume+20)%101;}
        }
        fn scrub(&mut self,p:P){
            let n=FRAMES[self.sel]as f32;
            self.at=(((p.x-186)as f32/536.).clamp(0.,1.)*(n-1.)+0.5)as usize as f32/n;
            self.play=false;
        }
        unsafe fn input(&mut self,id:u32,p:P,now:u64)->usize{
            self.hover=p;
            let(x,y)=(p.x,p.y);
            if id==0x215 || id==0x202 {
                if self.thing!=0 {
                    if self.thing==5 {self.room.chase=false;self.room.begin(PET,now);}
                    if self.thing==1 && now-self.down_at>90 {self.vel=(0.,0.);}
                    else if self.thing==1 && self.vel.0.abs()+self.vel.1.abs()<20. {self.vel=if self.ball.0>375.{(-295.,-94.)}else{(295.,-94.)};}
                    self.thing=0;ReleaseCapture();
                }
                return 0;
            }
            if id==0x200 {
                if self.menu.x!=0 && within(p,self.menu.x,self.menu.y,156,167) {self.over_menu=within(p,self.menu.x,self.menu.y+83,156,28);}
                match self.thing{
                    1=>{
                        let to=((x as f32+self.offset.0).clamp(47.,706.),(y as f32+self.offset.1).clamp(131.,297.));
                        let sec=(now-self.down_at).max(6)as f32*0.001;
                        self.vel=lerp(self.vel,(((to.0-self.ball.0)/sec).clamp(-1300.,1300.),((to.1-self.ball.1)/sec).clamp(-900.,900.)),0.58);
                        self.ball=to;self.down_at=now;
                    }
                    2=>self.files[self.chosen]=P{x:(x+self.offset.0 as i32).clamp(77,682),y:(y+self.offset.1 as i32).clamp(111,267)},
                    3=>self.origin=P{x:(x+self.offset.0 as i32).clamp(22,448),y:(y+self.offset.1 as i32).clamp(90,195)},
                    4=>self.scrub(p),
                    _=>()
                }return 0;
            }
            if id!=0x201 && id!=0x204{return 0;}
            self.until=0;
            if id==0x201{
                if within(p,146,14,84,38){self.tab=4;self.menu.x=0;return 0;}
                if within(p,232,14,124,38){self.tab=3;self.room=Room::new();return 0;}
                if within(p,358,14,378,38){self.tab=((x-358)/126)as usize;self.detail=false;self.menu.x=0;return 0;}
                for (a,w,cmd) in [(16,116,8),(140,122,9),(270,112,6),(390,108,5),(506,70,3),(584,88,2),(680,60,1)] {
                    if within(p,a,576,w,32){return cmd;}
                }
            }
            if self.tab==0 {
                if self.menu.x!=0 && id==0x201 {
                    let m=self.menu;self.menu.x=0;
                    let mx=if m.x>390{m.x-137}else{m.x+156};
                    if self.over_menu && within(p,mx,m.y+82,137,34){self.card=1;}
                    self.over_menu=false;
                    if within(p,m.x,m.y+3,156,162){
                        match (y-m.y-3)/27 {
                            0=>self.card=1,1=>self.card=2,
                            2=>{self.copies=2;self.files[1]=P{x:(self.files[0].x-42).max(77),y:(self.files[0].y+70).min(267)};self.chosen=1;}
                            3|4=>self.card=1,
                            _=>{if self.chosen==0 {self.files[0]=self.files[1];}self.copies=self.copies.saturating_sub(1);self.chosen=0;self.card=0;}
                        }
                    }return 0;
                }
                self.menu.x=0;
                for i in 0..12{
                    if within(p,23+(i%6)as i32*120,362+(i/6)as i32*99,113,95) && id==0x201{
                        if i==11{return 6;}
                        self.demo(ACTIONS[i],now);return 0;
                    }
                }
                if self.card!=0 && within(p,self.origin.x,self.origin.y,286,156){
                    if within(p,self.origin.x+4,self.origin.y+4,30,30){self.card=0;}
                    else if y<self.origin.y+38 && id==0x201 {self.grab(3,self.origin.x as f32,self.origin.y as f32,p,now);}
                    return 0;
                }
                if within(p,645,314,82,29){
                    self.copies=1;self.chosen=0;self.card=0;self.files[0]=P{x:667,y:116};
                    self.ball=(532.,272.);self.vel=(0.,0.);return 0;
                }
                for i in (0..self.copies).rev(){
                    let f=self.files[i];
                    if within(p,f.x-53,f.y-24,106,73){
                        self.chosen=i;
                        if id==0x204 {self.menu=P{x:x.min(574),y:y.min(181)};self.over_menu=false;}
                        else if self.click_file==i && now-self.click_time<475 {self.card=1;self.click_file=3;}
                        else{self.click_time=now;self.click_file=i;self.grab(2,f.x as f32,f.y as f32,p,now);}
                        return 0;
                    }
                }
                if within(p,self.ball.0 as i32-26,self.ball.1 as i32-26,52,52)&&id==0x201{
                    self.grab(1,self.ball.0,self.ball.1,p,now);self.vel=(0.,0.);
                }
            }else if self.tab==4 && id==0x201 {return self.tricks_input(p);}else if self.tab==3 && id==0x201 {self.room_input(p,now);}else if self.tab==1 && id==0x201{
                if !self.detail{
                    if within(p,18,74,724,488){
                        self.sel=(((y-74)/61)*2+(x-18)/364)as usize;self.detail=true;self.at=0.;
                    }
                }else if within(p,590,74,146,34){self.detail=false;}
                else if within(p,449,74,132,34){self.tab=2;self.play=true;}
                else if within(p,20,116,720,440){
                    let n=FRAMES[self.sel]as i32;
                    let cols=if n<=16{4}else if n<=24{6}else{8};
                    let i=(y-116)/(440/((n+cols-1)/cols))*cols+(x-20)/(720/cols);
                    if i<n {self.at=i as f32/n as f32;self.play=false;self.tab=2;}
                }
            }else if self.tab==2 && id==0x201 {
                if within(p,594,91,128,33){self.bones=!self.bones;}
                for i in 0..16 {
                    let (a,b,w)=choice(i);
                    if within(p,a,b,w,34){self.sel=i;self.play=true;self.at=0.;}
                }
                if within(p,24,438,120,120){self.dir=((y-438)/40*3+(x-24)/40)as usize;}
                if within(p,485,442,252,37){self.speed=((x-485)/84)as usize;}
                if within(p,239,442,86,37){self.play=!self.play;}
                if within(p,180,442,51,37)||within(p,333,442,51,37){
                    self.play=false;let n=FRAMES[self.sel];
                    self.at=(((self.at*n as f32+0.001)as usize+if x<235{n-1}else{1})%n)as f32/n as f32;
                }
                if within(p,175,497,561,45){self.grab(4,0.,0.,p,now);self.scrub(p);}
            }
            0
        }
        unsafe fn grab(&mut self,id:i32,x:f32,y:f32,p:P,now:u64){
            self.thing=id;self.offset=(x-p.x as f32,y-p.y as f32);self.down_at=now;SetCapture(self.h);
        }
    }
    fn active_panel(s:&Panel,now:u64,dx:i32,dy:i32)->bool{
        s.thing!=0 || dx!=0 || dy!=0 || now<s.until || now<s.mouse_until || s.vel.0.abs()+s.vel.1.abs()>2.
    }
    fn choice(i:usize)->(i32,i32,i32){
        if i<7 {(22+i as i32*103,310,97)}
        else if i<11 {(22+(i as i32-7)*180,351,174)}
        else {(22+(i as i32-11)*144,392,138)}
    }

    // Read the default playback endpoint. No recording or volume changes.
    #[repr(C,align(4))]
    struct Guid([u8;16]);
    #[link(name="ole32",kind="raw-dylib")]
    extern "system" {
        fn CoInitializeEx(reserved:H,mode:u32)->i32;
        fn CoCreateInstance(cls:*const Guid,outer:H,ctx:u32,iid:*const Guid,out:*mut H)->i32;
    }
    unsafe fn method(obj:H,i:usize)->H { *(*(obj as *const *const H)).add(i) }
    unsafe fn drop_com(obj:H){
        if obj!=0 {
            let release:unsafe extern "system" fn(H)->u32=core::mem::transmute(method(obj,2));release(obj);
        }
    }
    unsafe fn endpoint()->H{
        let cls=Guid([0x95,0x03,0xde,0xbc,0x2f,0xe5,0x7c,0x46,0x8e,0x3d,0xc4,0x57,0x92,0x91,0x69,0x2e]);
        let iid=Guid([0xd2,0x64,0x56,0xa9,0x14,0x96,0x35,0x4f,0xa7,0x46,0xde,0x8d,0xb6,0x36,0x17,0xe6]);
        let vid=Guid([0x82,0x2c,0xdf,0x5c,0x1e,0x84,0x46,0x45,0x97,0x22,0x0c,0xf7,0x40,0x78,0x22,0x9a]);
        let (mut en,mut device,mut vol)=(0,0,0);
        if CoCreateInstance(&cls,0,1,&iid,&mut en)<0 || en==0{return 0;}
        let get:unsafe extern "system" fn(H,i32,i32,*mut H)->i32=core::mem::transmute(method(en,4));
        if get(en,0,1,&mut device)>=0 && device!=0{
            let activate:unsafe extern "system" fn(H,*const Guid,u32,H,*mut H)->i32=core::mem::transmute(method(device,3));
            if activate(device,&vid,23,0,&mut vol)<0 {vol=0;}
            drop_com(device);
        }
        drop_com(en);vol
    }
    unsafe fn read_volume(v:H)->i32{
        if v==0{return -1;}
        let scalar:unsafe extern "system" fn(H,*mut f32)->i32=core::mem::transmute(method(v,9));
        let mute:unsafe extern "system" fn(H,*mut i32)->i32=core::mem::transmute(method(v,15));
        let mut muted=0;let mut level=0.;
        if scalar(v,&mut level)<0 || mute(v,&mut muted)<0 {-1}
        else if muted!=0{0}else{(level*100.+0.5)as i32}
    }
    use core::sync::atomic::{AtomicBool,AtomicUsize,Ordering::Relaxed};
    static CUSTOM:AtomicBool=AtomicBool::new(false);
    unsafe fn cursor(mode:usize,old:bool)->bool{
        if old {SystemParametersInfoW(0x57,0,0,0);CUSTOM.store(false,Relaxed);}
        if mode==2{return false;}
        let bytes:&[u8]=if mode==0{include_bytes!("point.bin")}else{include_bytes!("paw.bin")};
        let cur=CreateIconFromResourceEx(bytes.as_ptr(),bytes.len()as u32,0,0x30000,32,32,0);
        let ok=cur!=0&&SetSystemCursor(cur,32512)!=0;CUSTOM.store(ok,Relaxed);ok
    }
    unsafe fn time(start:u64,freq:u64)->u64{let mut now=0;QueryPerformanceCounter(&mut now);(now-start)*1000/freq}
    unsafe extern "system" fn studio(inst:usize)->u32{
        let mut panel:Option<Panel>=None;
        let mut msg:Msg=core::mem::zeroed();
        let (mut start,mut freq)=(0,0);QueryPerformanceFrequency(&mut freq);QueryPerformanceCounter(&mut start);
        let mut lastdraw=0;
        let mut last_volume=0;
        let mut static_tricks=None;
        let mut open=true;
        let mut last=P::default();
        loop {
            let now=time(start,freq);
            let flags=STATE.load(Relaxed);
            let (orange,sound,paused)=(flags&1!=0,flags&2!=0,flags&4!=0);
            let kind=(flags>>8)&255;
            let indicator=flags>>16;
            while PeekMessageW(&mut msg,0,0,0,1)!=0{
                if msg.id==0x8050 {
                    if let Some(s)=&mut panel {
                        if s.tab==3 && s.thing==0 {
                            if matches!(msg.w,BOX|PET|FEED){s.room.begin(msg.w,now);}
                            else if msg.w==0{s.room.surprise(now);}
                        }
                    }
                }else if msg.id==STUDIO {
                    if let Some(s)=&panel {
                        if IsIconic(s.h)!=0{ShowWindow(s.h,9);SetForegroundWindow(s.h);}
                        else{CLOSE=true;}
                    }else{open=true;}
                }else{
                    if let Some(s)=&mut panel{
                        if msg.hw==s.h{
                            if msg.id==0x100 && msg.w==27 {CLOSE=true;}
                            if matches!(msg.id,0x200|0x201|0x202|0x204|0x215){
                                let q=s.point(msg.pt);
                                let cmd=s.input(msg.id,q,now);
                                if cmd!=0 {notify(COMMAND,cmd,0);}
                            }
                        }
                    }
                    DispatchMessageW(&msg);
                }
            }
            if CLOSE {CLOSE=false;open=false;static_tricks=None;if let Some(s)=panel.take(){s.close();}}
            if open {
                let mut s=Panel::new(inst as H);
                s.draw(now,orange,sound,paused,kind);
                ShowWindow(s.h,5);s.present();SetForegroundWindow(s.h);panel=Some(s);open=false;
            }
            let mut inside=false;
            let mut over_room=false;
            let mut action=0;
            let mut delay=500;
            if let Some(s)=&mut panel {
                if IsIconic(s.h)==0 {
                    if s.thing!=0 && GetCapture()!=s.h {s.thing=0;}
                    let mut pt=last;GetCursorPos(&mut pt);
                    let (dx,dy)=(pt.x-last.x,pt.y-last.y);last=pt;
                    s.hover=s.point(pt);
                    inside=within(s.hover,0,0,WIDTH,HEIGHT) && GetForegroundWindow()==s.h;
                    over_room=inside && s.tab==3 && within(s.hover,15,74,731,310);
                    if indicator!=0 {s.indicator=indicator;s.mouse_until=now+120;}
                    let vol=VOL.load(Relaxed);
                    if vol!=last_volume {last_volume=vol;s.volume=(vol&127)as i32;s.show_vol=now+1250;s.until=0;}
                    if indicator==ROLL{s.until=0;}
                    if now<s.until && inside {action=(s.override_k+1)|((s.volume as usize)<<8)|((s.since as usize)<<16);}
                    if s.thing==1 {action=0xff;}
                    let rate=if s.tab==4{50}else if s.tab==1&&!s.detail {66}else if s.tab==0&&!active_panel(s,now,dx,dy){64}else{32};
                    if now-lastdraw>=rate {
                        // Keep the existing back buffer while all trick cards are still.
                        let still=s.tab==4 && PERFORMING.load(Relaxed)==0 && !within(s.hover,20,120,719,356);
                        let key=if still {Some((s.h,flags&7,s.hover.x,s.hover.y,WHEEL_MODE.load(Relaxed),LIGHTNING.load(Relaxed),AUTOPLAY.load(Relaxed),BREAK_MODE.load(Relaxed),selected()))}else{None};
                        if !still || key!=static_tricks {s.draw(now,orange,sound,paused,kind);}
                        static_tricks=key;
                        s.present();lastdraw=now;
                    }
                    delay=rate.saturating_sub(time(start,freq)-lastdraw).clamp(1,32)as u32;
                }
            }
            OVER_ROOM.store(over_room,Relaxed);LAB.store(inside,Relaxed);DEMO.store(action,Relaxed);
            MsgWaitForMultipleObjects(0,0,0,delay,0x4ff);
        }
    }
    unsafe fn stamp()->u64{let mut q=0;QueryPerformanceCounter(&mut q);q}
    unsafe fn tracker_hz()->u64{
        let dc=GetDC(0);let rate=GetDeviceCaps(dc,116);ReleaseDC(0,dc);
        let hz=if rate<45{60}else{rate};
        (if hz<=80{hz*3}else{hz*2}).clamp(144,360) as u64
    }
    unsafe fn sleep_until(timer:H,deadline:u64,freq:u64){
        let remaining=deadline.saturating_sub(stamp());
        if remaining==0 {return;}
        let due=-((remaining*10_000_000/freq).max(1)as i64);
        if timer!=0 && SetWaitableTimer(timer,&due,0,0,0,0)!=0{
            MsgWaitForMultipleObjects(1,&timer as *const H as H,0,20,0x4ff);
        }else{
            MsgWaitForMultipleObjects(0,0,0,((remaining*1000+freq-1)/freq)as u32,0x4ff);
        }
    }
    #[cfg(not(any(probe,film)))]
    #[no_mangle]
    pub unsafe extern "system" fn entry()->! {
        if SetProcessDpiAwarenessContext(-4)==0{SetProcessDPIAware();}
        let mutex=CreateMutexW(0,0,wide::<32>("Local\\MishoCat.v1").as_ptr());
        if mutex!=0&&GetLastError()==183 {fail("Misho is already running. Exit the previous cat with Ctrl+Alt+Q, then open Misho Cat.")}
        let inst=GetModuleHandleW(0);
        register(inst);
        let h=CreateWindowExW(0x080800a8,wide::<12>("STATIC").as_ptr(),0,0x80000000,0,0,128,128,0,0,inst,0);
        if h==0{fail("Could not create the desktop overlay.")}
        let sprite=Surface::new(128,128);
        let toys=CreateWindowExW(0x080800a8,wide::<12>("STATIC").as_ptr(),0,0x80000000,0,0,128,128,0,0,inst,0);
        if toys==0{fail("Could not create a transparent toy.")}
        let toy_sprite=Surface::new(128,128);
        let mut toy_visible=false;
        let mut play=Play::new(stamp());
        let mut manual_due=0;
        let mut explicit=0;
        let mut had_play=false;
        let mut previous_idle=0;
        let mut style=ScrollStyle::new();
        let mut electricity=true;
        for (i,&key) in b"QPSCMOTRJFBKL".iter().enumerate(){
            if RegisterHotKey(0,i as i32+1,0x4003,key as u32)==0 && i==0 {fail("Ctrl+Alt+Q is already in use. Exit the previous cat first.")}
        }
        MAIN.store(GetCurrentThreadId()as usize,Relaxed);
        let mut studio_id=0;
        if CreateThread(0,0,studio,inst as usize,0,&mut studio_id)==0{fail("Cannot open the animation studio.")}
        let mut mouse_id=0;
        if CreateThread(0,0,listen,inst as usize,0,&mut mouse_id)==0{fail("Mouse tracking unavailable.")}
        let has_com=CoInitializeEx(0,0)>=0;
        let mut audio=if has_com{endpoint()}else{0};
        let mut level=read_volume(audio);
        let mut next_vol=0;
        let mut next_device=30000;
        let mut keytime=0;
        let mut sound=false;
        let mut voiced=0;
        let mut ready=false;
        let mut last=P::default();GetCursorPos(&mut last);
        let (mut start,mut freq)=(0,0);QueryPerformanceFrequency(&mut freq);QueryPerformanceCounter(&mut start);
        let (mut precise,mut paused,mut visible,mut orange)=(false,false,false,false);
        let (mut scale,mut mode)=(1usize,0usize);
        let mut anchor=last;let mut held=0;
        
        let mut offset=(0.,0.);
        let mut approach=0.85f32;
        let mut motion=Motion::new();
        let (mut prev,mut lastdraw)=(0,0);
        let mut msg:Msg=core::mem::zeroed();
        let mut ci=CI{size:core::mem::size_of::<CI>()as u32,flags:1,cursor:0,p:last};
        let wait=LoadCursorW(0,32514);let busy=LoadCursorW(0,32650);
        let mut changed=cursor(mode,false);
        let mut pending=0;
        let mut event_at=last;
        let mut wheel=0i32;
        let mut indicator=0;
        let mut show_until=0;
        let mut demo_stamp=0;
        let mut demo_start=0;
        let mut last_body=last;
        let mut last_kind=IDLE;
        let mut drag_latch=false;
        let mut contact=0;
        let mut arm=last;
        let mut hz=tracker_hz();
        let mut next=0;
        let mut next_image=0;
        let timer=CreateWaitableTimerExW(0,0,2,0x100002);
        loop {
            while PeekMessageW(&mut msg,0,0,0,1)!=0 {
                let cmd=match msg.id {
                    PRESS=>{pending=msg.w;event_at=unpack(msg.l);0}
                    SCROLL=>{wheel=wheel.saturating_add(msg.l as i32);0}
                    COMMAND|0x312=>msg.w,
                    WAKE_EVENT=>0,
                    FAILED=>fail("Mouse events unavailable."),
                    0x12|0x16=>1,
                    0x7e=>{hz=tracker_hz();0}
                    _=>{DispatchMessageW(&msg);0}
                };
                match cmd {
                    1=>{if changed {cursor(2,true);}if precise{timeEndPeriod(1);}drop_com(audio);ExitProcess(0)}
                    2=>{
                        paused=!paused; ShowWindow(h,0);visible=false;PERFORMING.store(0,Relaxed);
                        ShowWindow(toys,0);toy_visible=false;had_play=false;
                        play.reset(time(start,freq));play.requested=false;
                        changed=cursor(if paused{2}else{mode},changed);
                        motion=Motion::new();motion.idle=time(start,freq);
                        GetCursorPos(&mut last);
                    }
                    3=>scale=(scale+1)%3,
                    4=>{mode=(mode+1)%3;if !paused {changed=cursor(mode,changed);}}
                    5=>{sound=!sound;if sound{if !ready {prepare_sound();ready=true;}meow();}}
                    6=>orange=!orange,
                    7=>{PostThreadMessageW(studio_id,STUDIO,0,0);}
                    8=>{
                        let enabled=!AUTOPLAY.load(Relaxed);
                        AUTOPLAY.store(enabled,Relaxed);
                        play.reset(time(start,freq));play.requested=false;
                    }
                    13=>{electricity=!electricity;LIGHTNING.store(electricity,Relaxed);next_image=0;}
                    100..=115=>if !paused {
                        explicit=CHOICES[cmd-100];
                        play.requested=true;manual_due=time(start,freq)+180;
                    }
                    9..=12=>if !paused {
                        explicit=match cmd{10=>FEED,11=>BOX,12=>PET,_=>0};
                        if OVER_ROOM.load(Relaxed) {
                            PostThreadMessageW(studio_id,0x8050,explicit,0);explicit=0;
                        }else{
                            play.requested=true;
                            manual_due=time(start,freq)+210;
                        }
                    }
                    _=>()
                }
            }
            if paused{
                STATE.store((orange as usize)|((sound as usize)<<1)|4,Relaxed);
                if precise{timeEndPeriod(1);precise=false;}
                pending=0;wheel=0;contact=0;next=0;
                MsgWaitForMultipleObjects(0,0,0,500,0x4ff);continue;
            }
            let q=stamp();
            if q<next && pending==0 && wheel==0{
                let mut at=last;
                if had_play {GetCursorPos(&mut at);}
                if at.x==last.x && at.y==last.y {sleep_until(timer,next,freq);continue;}
            }
            let now=(q-start)*1000/freq;
            let dt=(now-prev).max(1);
            prev=now;
            let mut p=last;GetCursorPos(&mut p);
            let dx=p.x-last.x;let dy=p.y-last.y;last=p;
            let mut click=pending;pending=0;
            let delta=wheel;wheel=0;
            let down=if GetAsyncKeyState(4)<0 {BOTH}else if GetAsyncKeyState(1)<0{LEFT}else if GetAsyncKeyState(2)<0{RIGHT}else{0};
            if click!=0 {
                anchor=event_at;contact=click;arm=last_body;drag_latch=false;
            }else if down!=held && down!=0 {
                if contact!=down || now>motion.began+60 {anchor=p;click=down;contact=down;arm=last_body;}
                drag_latch=false;
            }
            if down==0 && drag_latch {contact=0;motion.until=0;drag_latch=false;}
            held=down;
            drag_latch|=click==0 && held!=0 && (p.x-anchor.x).abs()+(p.y-anchor.y).abs()>5;
            let drag=drag_latch;
            let mut volume=false;
            if now>=keytime && (GetAsyncKeyState(0xad)!=0 || GetAsyncKeyState(0xae)!=0 || GetAsyncKeyState(0xaf)!=0){
                volume=true;keytime=now+115;
            }
            if now>=next_vol || volume{
                if has_com && now>=next_device && dx==0 && dy==0 && held==0 && click==0 && delta==0 {
                    let v=endpoint();drop_com(audio);audio=v;next_device=now+30000;
                }
                let v=read_volume(audio);
                if v>=0 && level>=0 && v!=level {volume=true;}
                if v<0 && audio!=0 {drop_com(audio);audio=0;next_device=now+1500;}
                level=v;next_vol=now+190;
                if volume {VOL.store(((now as usize)<<8)|level.max(0)as usize,Relaxed);}
            }
            GetCursorInfo(&mut ci);
            let loading=ci.cursor!=0 && (ci.cursor==wait||ci.cursor==busy);
            let input=dx!=0||dy!=0||held!=0||click!=0||delta!=0||volume;
            if had_play && (input||loading) {
                motion.prev=last_kind;
                motion.until=0;
                arm=p;
            }
            let spinning=motion.left>0.;
            let mut a=motion.tick(now,dt,dx,dy,delta,click,held,drag,loading,volume,orange);
            style.apply(&mut a,now,delta,spinning,&mut play);
            if a.kind!=ROLL || !electricity || held!=0 || click!=0 {a.charge.fade=0.;}
            if a.kind==MEOW {a.vol=level;}
            let mut demo=false;
            let in_lab=LAB.load(Relaxed);
            let action=DEMO.load(Relaxed);
            if action!=demo_stamp {demo_stamp=action;demo_start=now;}
            if action==255 && click==0 {a.kind=DRAG;}
            else if action!=0 && delta==0 && !volume && click==0 && !drag {
                let k=(action&255)-1;
                a=frame(k,cycle(now-demo_start,k),orange);demo=true;
                if k==MEOW {a.vol=((action>>8)&127)as i32;}
            }
            if delta!=0||held!=0||click!=0 {
                indicator=if delta!=0{ROLL}else if click!=0{click}else{held};show_until=now+100;
            }
            if now>=show_until {indicator=0;}

            if sound && now>=voiced && (click!=0 || volume || (demo&&a.kind==MEOW)) {meow();voiced=now+740;}
            let quiet=now-motion.idle;
            let active=quiet<330||now<motion.until||demo||loading||matches!(a.kind,LIE|WAKE|ROLL)|| (motion.sit_at..motion.sit_at+780).contains(&quiet);
            let z=[0.86,1.21,1.54][scale];
            a.size=z;
            let left=GetSystemMetrics(76);let right=left+GetSystemMetrics(78);
            let top=GetSystemMetrics(77);let bottom=top+GetSystemMetrics(79);
            if !matches!(a.kind,OIIA|TWIRL) {
                if p.x<left+47 {a.dir=-1.;}else if p.x>right-47{a.dir=1.;}
            }
            let cap=Rect{x:left,y:top,r:right,b:bottom};
            // Keep the last approach direction when the mouse settles before a press.
            if dx!=0 || dy!=0 {approach=motion.view.clamp(-1.,1.);}
            let compact=in_lab||mode==0;
            let gap=if compact {20.-6.*approach.abs()}else{29.};
            let goal=(a.dir*gap*z,if compact {17.*approach*z}else{(12.*approach-4.)*z});
            offset=lerp(offset,goal,if !visible{1.}else{dt as f32/(dt as f32+25.)});
            let tx=(p.x as f32-offset.0).clamp(left as f32+22.*z,right as f32-22.*z);
            let ty=(p.y as f32-offset.1).clamp(top as f32+if matches!(a.kind,MEOW|PURR|DIZZY){39.*z}else{26.*z},bottom as f32-22.*z);
            let pos=(tx,ty);
            let away=(p.x-anchor.x).abs()+(p.y-anchor.y).abs();
            if held==0 && click==0 && contact!=0 && away>12 {
                contact=0;
                if matches!(motion.event,LEFT|RIGHT|BOTH) {motion.until=0;}
            }
            let touching=click!=0 || (contact!=0 && (held!=0|| (now<motion.until && matches!(a.kind,LEFT|RIGHT|BOTH)))&&!demo);
            let mut body=if touching || drag || (action==255&&click==0) {
                if drag || (action==255&&click==0) {
                    a.kind=DRAG;
                    pose_at(&mut a,pos,p,cap)
                }else{
                    a.kind=contact;
                    pose_at(&mut a,(arm.x as f32,arm.y as f32),anchor,cap)
                }
            }else{
                if !demo && matches!(a.kind,LEFT|RIGHT|BOTH) {
                    a.kind=if motion.speed>0.62{RUN}else{WALK};a.progress=motion.phase;
                }
                P{x:nearest(pos.0),y:nearest(pos.1)}
            };
            let allow=(ci.flags&1!=0 || in_lab) && !OVER_ROOM.load(Relaxed);
            if play.requested && (dx!=0||dy!=0||delta!=0||volume) {play.requested=false;}
            let blocked=input||drag||loading||demo||!allow||action==255||motion.left>0.;
            if blocked {
                if play.kind!=0 {play.reset(now);}
                previous_idle=0;
            }else {
                if previous_idle==0 {
                    play.reset(now);previous_idle=now.max(1);
                    motion.sit_at=680+play.roll(601)as u64;
                    motion.rest_pose=SIT;
                }
                let manual=play.requested && now>=manual_due;
                if manual || (play.kind==0 && AUTOPLAY.load(Relaxed) && now>=play.due && now>=motion.until) {
                    let k=if manual {
                        let chosen=if explicit==0 {play.pick()}else{explicit};
                        play.requested=false;explicit=0;
                        chosen
                    }else{play.pick()};
                    motion.until=0;contact=0;
                    play.begin(k,now,pos,z,area(p,cap),had_play && matches!(last_kind,SLEEP|LIE));
                    motion.rest_pose=match play.ending {WATCH=>WATCH,SIT|GROOM|PET=>SIT,_=>IDLE};
                }
            }
            let mut object=None;
            let was_playing=had_play;
            had_play=false;
            if let Some(scene)=play.at(now,orange) {
                a=scene.anim;body=to_point(scene.body);object=scene.toy;
                had_play=true;
            }
            PERFORMING.store(if had_play{play.kind}else{0},Relaxed);
            let active=active||(had_play && a.kind!=SLEEP);
            let changed_scene=was_playing!=had_play;
            if !allow && visible {ShowWindow(h,0);visible=false;}
            if object.is_none() && toy_visible {ShowWindow(toys,0);toy_visible=false;}
            STATE.store(orange as usize|((sound as usize)<<1)|(a.kind<<8)|(indicator<<16),Relaxed);
            let rate=if a.kind==SLEEP{125}else{45};
            // Translation follows the latest input even when the underlying animation is unchanged.
            let dirty= changed_scene || !visible || a.kind!=last_kind || click!=0 || delta!=0 ||
                if active {had_play || q>=next_image || (a.aim.is_some() && (dx!=0||dy!=0))}else{now-lastdraw>=rate};
            let mut actual=body;
            if allow && dirty {
                if let Some((at,obj))=object {
                    let dest=to_point(at);
                    (&mut *(&raw mut DESKTOP)).render(&mut *toy_sprite.raw,obj);
                    if UpdateLayeredWindow(toys,0,&P{x:dest.x-64,y:dest.y-64},&P{x:128,y:128},toy_sprite.dc,&P::default(),0,&0x01ff0000,2)!=0 && !toy_visible{
                        ShowWindow(toys,4);toy_visible=true;
                    }
                }
                (&mut *(&raw mut DESKTOP)).render(&mut *sprite.raw,a);
                lastdraw=now;last_kind=a.kind;
                let image_step=if had_play {freq/60}else{freq/(hz/2).max(90)};
                if next_image<=q {next_image=if q-next_image>=image_step {q+image_step}else{next_image+image_step};}
                if UpdateLayeredWindow(h,0,&P{x:body.x-64,y:body.y-64},&P{x:128,y:128},sprite.dc,&P::default(),0,&0x01ff0000,2)==0{
                    if changed{cursor(2,true);}fail("Cannot display Misho.")
                }
                if !visible {ShowWindow(h,4);visible=true;}
            }else if allow && (body.x!=last_body.x || body.y!=last_body.y){
                if SetWindowPos(h,0,body.x-64,body.y-64,0,0,0x215)==0 {actual=last_body;next_image=0;}
            }
            last_body=actual;
            if active {
                if !precise && timer==0 {precise=timeBeginPeriod(1)==0;}
                let step=if had_play {freq/60}else{freq/hz};
                if changed_scene {next=0;next_image=0;}
                if q>=next {next=if q-next>=step {q+step}else{next+step};}
                if had_play {SLEEPING.store(true,Relaxed);}
                sleep_until(timer,next,freq);
                if had_play {SLEEPING.store(false,Relaxed);}
            }else{
                if precise{timeEndPeriod(1);precise=false;}
                next=0;
                SLEEPING.store(true,Relaxed);
                let mut check=p;GetCursorPos(&mut check);
                if p.x==check.x && p.y==check.y {
                    MsgWaitForMultipleObjects(0,0,0,if a.kind==SLEEP{120}else{42},0x4ff);
                }
                SLEEPING.store(false,Relaxed);
            }
        }
    }
    #[cfg(probe)]
    include!("lively_tests.rs");
    #[cfg(film)]
    include!("joy_film.rs");
}

