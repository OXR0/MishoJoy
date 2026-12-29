// Additional desktop-only poses. The studio's original sixteen animations retain their indices.
const TWIRL:usize=18;
const OIIA:usize=19;
const GROOM:usize=20;
const STALK:usize=21;
const POUNCE:usize=22;
const BALL:usize=23;
const MOUSE:usize=24;
const MOTH:usize=25;
fn beat(t:f32,start:f32,end:f32)->f32{smooth((t-start)/(end-start))}
fn turn_amount(k:usize,u:f32)->f32 {
    if k==OIIA {3.*beat(u,0.085,0.446)+5.*beat(u,0.531,0.934)}
    else {2.*beat(u,0.,1.)}
}
impl Canvas {
    fn toy(&mut self,k:usize,t:f32) {
        let dark=0xff3d3445;
        if k==BALL {
            for (r,c) in [(7.6,W),(6.65,0xffa5304c),(5.88,0xfff36073)] {self.dot(0.,0.,r,c);}
            self.a=cs(t);self.b=sn(t);
            for j in [-1.,0.,1.] {
                for i in -9..=9 {
                    let x=i as f32*0.52;let y=j*2.65+1.1-0.12*x*x;
                    if x*x+y*y<29. {self.dot(x,y,0.53,0xffffbe94);}
                }
            }
            self.a=1.;self.b=0.;self.dot(-2.4,-2.4,1.27,W);
        }else if k==MOUSE {
            for (e,c) in [(1.,W),(0.,0xff756b99)] {
                for i in 0..29{
                    let q=i as f32/28.;
                    self.dot(-4.-10.*q,1.+sn(5.*q+t)*q*2.,0.84+e,if e>0.{W}else{0xffe37091});
                }
                self.line(-2.,0.,6.,2.,5.+e,2.+e,c);
                self.dot(1.,-4.,2.8+e,c);
            }
            self.dot(1.,-4.,1.6,0xffff99ad);
            self.dot(4.,0.,0.96,dark);self.dot(7.5,2.,1.2,0xffde4566);
            self.dot(-4.,-2.,1.05,0xffc3b8dc);
        }else{
            let w=0.58+0.42*cs(t*1.4);
            for (e,c) in [(1.05,W),(0.,dark)] {
                for f in [-1.,1.] {
                    self.line(0.,0.,f*(2.+5.*w),-3.5,1.7+e,2.65+e,c);
                    self.line(0.,0.,f*(1.+4.3*w),2.9,1.7+e,2.1+e,c);
                    self.line(0.,-2.,f*2.,-6.,0.46+e,0.5+e,c);
                }
            }
            for f in [-1.,1.]{
                self.dot(f*(2.+5.*w),-3.5,1.96,0xff61dfcc);
                self.dot(f*(1.+4.3*w),2.9,1.32,GOLD);
            }
        }
    }
    // Project the spine, face, feet and tail through a full yaw turn; the far
    // half of the body is drawn first so the back hides the eyes on each pass.
    fn turn(&mut self,k:usize,u:f32,dir:f32,orange:bool,wheel:f32) {
        let rigid=k==OIIA;
        let cycles=turn_amount(k,u);
        let t=if wheel!=0. {wheel}else{cycles*TAU};
        let (s,c)=(sn(t),cs(t));
        let step=sn(t*3.);
        let lift=if rigid { -2.*sn(u*TAU*4.).abs() }else{-3.2*step.abs()};
        let proj=|x:f32,h:f32,z:f32|->Pt {((x*c+z*s)*dir,h+lift+0.25*(z*c-x*s))};
        self.face=1.;
        let coat=if orange{0xfff28c32}else{INK};
        let shade=if orange{0xffce601e}else{0xff15131a};
        let eye=if orange{0xff3b2018}else{GOLD};
        let compact=if rigid {1.}else{0.};
        let head=proj(0.,-7.+compact*3.,11.);
        let front=proj(0.,3.+compact*1.5,7.);
        let rear=proj(0.,3.,-9.);
        for m in (1..=12).rev() {
            let r=m as f32/12.;
            self.line(-11.*r,19.,11.*r,19.,r*4.,r*4.,((13-m)*3)<<24);
        }
        let racing=rigid && (wheel!=0. || (u>0.125 && u<0.411)||(u>0.56 && u<0.917));
        if racing {
            for i in 0..3 {
                for j in 0..24 {
                    let a=t*0.52+2.094*i as f32+j as f32*0.043;
                    self.dot(30.*cs(a),6.+sn(a)*7.,0.33+j as f32*0.03,if i==1{GOLD}else{W});
                }
            }
        }
        for outline in [true,false] {
            let e=if outline{1.3}else{0.};
            let fur=if outline{W}else{coat};
            for pass in [0,1] {
                if (c>=0.)==(pass==0) {
                    let mut prev=rear;
                    for i in 1..=24 {
                        let q=i as f32/24.;
                        let point=if rigid {
                            proj(10.*sn(q*3.1),6.+7.*q,-10.-9.*sn(q*3.1)+10.*q*q)
                        }else{
                            proj(-9.*q-4.*sn(q*3.2),3.-16.*q+q*3.*cs(t*3.+q),-9.-13.*sn(q*2.8))
                        };
                        let r=2.7-1.38*q+e;
                        self.link(prev,point,r+0.1,r,if orange&&!outline&&i%6<2 {shade}else{fur});
                        prev=point;
                    }
                }
                if pass==0 {
                    for side in [-1.,1.] {for end in [-1.,1.] {
                        let stride=if rigid{0.}else{step*end*side};
                        let root=proj(5.*side,4.,7.*end);
                        let tip=proj(5.75*side,15.-compact*1.2-stride.max(0.)*4.,8.*end+stride*7.);
                        self.link(root,tip,4.2+e,3.5+e,fur);
                    }}
                }
                if (c>=0.)==(pass==1) {
                    for side in [-1.,1.]{
                        let inner=proj(5.6*side,-11.+compact*3.,10.);
                        let tip=proj(8.3*side,-21.+compact*4.,10.);
                        self.link(inner,tip,5.4+e,0.94+e,fur);
                    }
                    self.dot(head.0,head.1,10.9+e,fur);
                    if !outline && c> -0.12 {
                        for side in [-1.,1.] {
                            if c+0.52*s*side>0. {
                                let pos=proj(4.44*side,-8.+compact*3.,18.);
                                self.dot(pos.0,pos.1,2.68,eye);
                                if !orange {self.dot(pos.0,pos.1,1.56,INK);}
                                else {self.dot(pos.0+0.4,pos.1-0.75,0.49,W);}
                            }
                        }
                        if c>0.36 {
                            let nose=proj(0.,-5.+compact*3.,19.);
                            self.dot(nose.0,nose.1,0.88,0xffff94a0);
                        }
                    }
                }
                if pass==0 {
                    self.link(rear,front,10.4+compact+e,9.3+compact+e,fur);
                    if orange&&!outline {
                        for i in [-1.,0.,1.] {
                            self.link(proj(0.,-5.,i*4.),proj(-4.*s,0.,i*4.),1.3,0.44,shade);
                        }
                    }
                }
            }
        }
    }
}
