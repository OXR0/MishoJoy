const PET:usize=27;
const FEED:usize=28;
const BOX:usize=29;
const DOT:usize=30;
const WATCH:usize=31;
static GEAR:core::sync::atomic::AtomicUsize=core::sync::atomic::AtomicUsize::new(0);
fn selected()->usize{GEAR.load(core::sync::atomic::Ordering::Relaxed)}
fn equip(n:usize){GEAR.store(n%5,core::sync::atomic::Ordering::Relaxed);}
impl Canvas {
    fn ribbon(&mut self,h:Pt,style:usize,s:f32){
        let (x,y)=h;
        if style==1 {
            let y=y+9.3;
            for f in [-1.,1.] {
                self.line(x,y,x+f*5.1,y-0.2,1.05,3.3,0xffb52240);
                self.line(x,y,x+f*5.0,y-0.65,0.6,2.6,0xffff5265);
                self.line(x+f*1.4,y,x+f*4.2,y-0.1,0.62,0.24,0xffb72d45);
            }
            self.dot(x,y,1.91,0xff981b35);self.dot(x,y-0.3,1.45,0xffff9091);
        }else if style==2{
            self.line(x-6.5,y+8.3,x+5.4,y+8.3,1.3,1.3,0xff4bddc8);
            let x=x+1.6*s;
            self.dot(x,y+11.,3.18,0xffad6e23);
            self.dot(x,y+10.55,2.8,GOLD);self.dot(x-0.9,y+9.5,0.77,W);
            self.line(x-1.8,y+11.6,x+1.8,y+11.6,0.45,0.45,0xff92611d);
            self.dot(x,y+11.8,0.74,0xff693913);
        }else if style==3{
            let y=y-9.;
            for f in [-1.,0.,1.]{
                let tip=(x+f*6.,y-6.2+1.6*f.abs());
                self.line(x+f*3.8,y,tip.0,tip.1,2.35,0.66,GOLD);
                self.dot(tip.0,tip.1,1.07,0xffffeb90);
            }
            self.line(x-5.,y+0.5,x+5.,y+0.5,1.26,1.26,0xffec9727);
            self.dot(x,y,1.27,0xffe22c51);
        }else if style==4{
            let x=x-6.3;let y=y-8.2;
            self.line(x,y,x+1.4,y-6.,0.83,0.54,0xff53a36b);
            self.line(x+1.,y-4.,x+6.5,y-7.,1.05,2.24,0xff89d654);
            self.line(x+1.,y-4.,x-3.5,y-8.,1.05,2.02,0xff56be72);
            self.line(x+1.,y-4.,x+5.8,y-6.5,0.51,0.26,0xffd5ff87);
        }
    }
    fn love(&mut self,u:f32,side:f32){
        if u<=0.||u>=1.{return;}
        let x=side*(14.+3.*sn(u*5.));let y= -13.-u*19.;
        let z=1.1*sn(u*3.14159);
        for f in [-1.,1.]{
            self.line(x+f*1.65*z,y,x,y+4.*z,2.15*z,0.28*z,0xffff6178);
        }
        self.dot(x-z*1.7,y-0.81*z,0.53*z,W);
    }
    fn plate(&mut self,u:f32){
        let x=18.;
        let y=15.;
        self.line(x-7.,y+5.,x+7.,y+5.,1.,1.,0xffab5844);
        for i in 0..5{
            self.line(x-8.+i as f32*0.7,y+i as f32,x+8.-i as f32*0.7,y+i as f32,1.34,1.34,0xfff57e58);
        }
        self.line(x-8.,y,x+8.,y,1.28,1.28,0xffffc893);
        self.dot(x,y+2.3,1.37,W);
        let grow=1.-beat(u,0.28,0.7);
        if grow>0.05 {
            let y=y-1.75-0.8*sn(u*TAU*3.);
            self.line(x-4.*grow,y,x+2.*grow,y,1.5*grow,2.88*grow,0xff4a99c1);
            for s in [-1.,1.] {self.line(x-3.*grow,y,x-6.*grow,y+s*2.35*grow,0.7*grow,0.87*grow,0xff347799);}
            self.dot(x+3.*grow,y-0.52*grow,0.68*grow,INK);
        }
        if u>0.68{self.love((u-0.68)/0.32,1.);}
    }
    fn carton(&mut self,u:f32,orange:bool,gear:usize){
        let coat=if orange{0xffed9034}else{INK};
        let eye=if orange{0xff301a12}else{GOLD};
        let dip=beat(u,0.12,0.26)-beat(u,0.49,0.61);
        let peek=beat(u,0.28,0.36)-beat(u,0.42,0.47);
        let jump=sn(beat(u,0.53,0.73)*3.14159);
        let hx=2.4*sn(u*TAU*2.);let hy=-9.+16.*dip-7.4*peek-4.5*jump;
        self.line(-18.,19.,18.,19.,3.,3.,0x19000000);
        // Ears, head and paws sit behind the near flap.
        for i in 0..10{self.line(-18.,-6.+i as f32,18.,-6.+i as f32,1.,1.,0xff91603e);}
        for (e,col) in [(1.18,W),(0.,coat)]{
            for s in [-1.,1.]{
                self.line(hx+s*6.,hy-4.,hx+s*8.6,hy-14.,5.+e,0.7+e,col);
            }
            self.line(hx-2.,hy,hx+2.,hy,10.+e,10.+e,col);
            self.line(0.,hy+1.,0.,6.,7.+e,9.2+e,col);
        }
        for f in [-1.,1.] {
            let x=hx+4.6*f;
            self.dot(x,hy,2.9,eye);
            if !orange{self.dot(x+0.64*sn(u*TAU*2.),hy,1.9,INK);}
            self.dot(x-0.66,hy-0.97,0.57,W);
        }
        self.ribbon((hx,hy),gear,sn(6.*u));
        let wiggle=sn(u*TAU*10.)*dip*1.2;
        for i in 0..19{
            let y=i as f32;
            let w=18.-y*0.05;
            self.line(-w+wiggle,y,w+wiggle,y,1.37,1.37,0xffaf6d3e);
            self.line(-w+wiggle+0.8,y,w+wiggle-0.8,y,0.92,0.92,0xffdf9d5b);
            self.line(-3.+wiggle,y,3.+wiggle,y,0.8,0.8,0xfff8c780);
        }
        for f in [-1.,1.]{
            self.line(17.*f+wiggle,0.,25.*f+wiggle,-4.+wiggle,1.75,1.26,0xffaf6d3e);
            self.line(17.*f+wiggle,-0.7,25.*f+wiggle,-4.6+wiggle,1.08,0.97,0xffffc68a);
            if dip<0.6 {
                self.dot(f*10.,dip*(-9.),3.99,W);
                self.dot(f*10.,dip*(-9.),3.14,coat);
            }
        }
        self.line(-17.+wiggle,0.,17.+wiggle,0.,0.78,0.78,0xffffdb9e);
        let x=wiggle;
        self.dot(x,10.,6.4,0xfffff5db);
        self.dot(x,11.,2.4,0xff7c4830);
        for i in [-1.,0.,1.] {self.dot(x+i*2.76,7.4+i.abs(),1.12,0xff7c4830);}
    }
}
