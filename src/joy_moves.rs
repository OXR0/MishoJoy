const HUG:usize=32;
const KNEAD:usize=33;
const WAVE:usize=34;
const BUBBLES:usize=35;
const DAISY:usize=36;
const DREAM:usize=37;
const FRIEND:usize=38;
fn special_ms(k:usize)->u64 {
    match k{HUG=>3220,KNEAD=>3720,WAVE=>2380,BUBBLES=>3890,DAISY=>3450,DREAM=>4600,FRIEND=>6900,_=>3000}
}
fn special(k:usize)->bool{(HUG..=DREAM).contains(&k)}
fn rush(u:f32)->f32{beat(u,0.06,0.23)*(1.-beat(u,0.79,0.97))}
impl Canvas {
    fn glitter(&mut self,x:f32,y:f32,s:f32,c:u32){
        if s<0.13{return;}
        for f in [-1.,1.]{
            self.line(x,y,x+f*s*2.3,y,0.95*s,0.17,c);
            self.line(x,y,x,y+f*s*3.1,0.98*s,0.16,c);
        }
    }
    fn pad(&mut self,p:Pt,r:f32,coat:u32){
        self.dot(p.0,p.1,r+0.78,W);
        self.dot(p.0,p.1,r,coat);
        self.dot(p.0,p.1+r*0.24,r*0.41,0xffff93a6);
        for f in [-1.,0.,1.] {
            self.dot(p.0+f*r*0.47,p.1-r*(0.49-f.abs()*0.16),0.18*r,0xffffaebb);
        }
    }
    fn teddy(&mut self,u:f32,coat:u32) {
        let hold=rush(u);
        let x=sn(u*TAU*2.)*1.6*hold;
        let y=10.-hold*(5.+sn(u*TAU*2.));
        let brown=0xff91543c;
        let tan=0xffe29a61;
        for s in [-1.,1.] {
            self.dot(x+s*5.3,y-4.,3.25,brown);
            self.dot(x+s*5.3,y-4.,2.25,0xffffcca3);
            self.dot(x+s*4.5,y+9.3,3.25,brown);
            self.dot(x+s*4.5,y+9.1,2.65,tan);
        }
        self.dot(x,y+6.5,5.8,tan);
        self.dot(x,y+7.,3.85,0xffffe0ba);
        self.line(x-1.,y,x+1.,y,6.0,6.0,brown);
        self.line(x-1.,y-0.25,x+1.,y-0.25,5.5,5.5,tan);
        for s in [-1.,1.] {
            self.dot(x+s*2.95,y-1.,0.89,INK);
            self.dot(x+s*3.7,y+1.,0.85,0xffe47154);
        }
        self.dot(x,y+1.7,2.5,0xffffeccd);
        self.line(x-0.48,y+0.85,x+0.48,y+0.85,0.81,0.81,0xff572e2c);
        self.line(x,y+1.,x,y+2.5,0.31,0.32,brown);
        for f in [-1.,1.]{
            let end=x+f*(10.-4.*hold);
            self.line(f*9.,5.,end,y+5.,3.55,3.1,coat);
            self.dot(end,y+5.,2.92,coat);
        }
        if u>0.15 {self.love((u-0.15)/0.85,1.);}
    }
    fn cushion(&mut self,u:f32,coat:u32) {
        let wave=sn(TAU*4.*u);
        let peach=0xffffb2c6;
        self.line(-12.,17.,12.,17.,6.4,6.4,0xffb9587d);
        self.line(-12.,16.,12.,16.,6.1,6.1,peach);
        for f in [-1.,1.] {
            let y=12.8+wave*2.5*f;
            self.dot(f*15.,13.2,3.75,peach);
            self.line(f*3.,15.,f*8.,y+2.,1.5,1.2,0xffea82a4);
            self.line(f*5.,3.,f*6.,y,3.88,3.48,coat);
            self.dot(f*6.,y,3.85,coat);
            self.dot(f*12.,18.,1.03,W);
        }
        self.heart(0.,16.8,0.63);
        self.love(frac(u*1.8),-1.);
    }
    fn bubbles(&mut self,u:f32,coat:u32) {
        let t=frac(u*2.);
        let side=if u<0.5{1.}else{-1.};
        let lift=beat(t,0.26,0.52)*(1.-beat(t,0.56,0.82));
        self.line(7.*side,4.,side*(9.+10.*lift),11.-18.*lift,4.,3.3,coat);
        self.pad((side*(9.+10.*lift),11.-18.*lift),3.65,coat);
        for i in 0..3 {
            let f=i as f32;
            let h=if i==0{t}else{frac(t+f*0.31)};
            let x=if i==0 {side*(22.+1.5*sn(h*TAU))}else{-side*(14.+5.*f+sn(6.*h)*2.)};
            let y=11.-42.*h;
            let r=if i==0 {6.8}else{2.+f*1.25};
            if i==0 && h>0.52{
                if h<0.72{
                    let b=(h-0.52)*5.;
                    for j in 0..7 {
                        let a=TAU*(j as f32/7.);
                        self.glitter(x+cs(a)*(5.+8.*b),-11.+sn(a)*(5.+8.*b),0.89*(1.-b),if j%2==0{GOLD}else{0xff46c8ee});
                    }
                }
            }else{
                self.dot(x,y,r+0.58,W);
                self.dot(x,y,r,0xff64bade);
                self.dot(x,y,r-0.88,0x905a8490);
                self.dot(x-r*0.34,y-r*0.44,r*0.25,W);
                self.dot(x+r*0.32,y+r*0.59,0.86,0xffffb7de);
            }
        }
    }
    fn daisy(&mut self,u:f32) {
        let wind=sn(u*10.)*1.6;
        let x=23.+wind;
        self.line(21.,15.,x,0.,1.14,0.81,0xff36886a);
        self.line(21.,10.,16.,7.,0.8,2.2,0xff68bf7c);
        self.line(21.,13.,26.,10.,0.73,2.3,0xff68bf7c);
        for i in 0..7{
            let a=i as f32*TAU/7.+wind*0.22;
            self.dot(x+4.*cs(a),4.*sn(a),2.58,0xffeb76a1);
            self.dot(x+4.*cs(a),4.*sn(a),1.95,0xffffdaec);
        }
        self.dot(x,0.,2.76,GOLD);
        self.dot(x-0.8,-0.6,0.8,W);
        if u>0.58 {
            let v=(u-0.58)/0.42;
            for i in 0..4{
                let d=i as f32;
                let y= -4.-(15.+3.*d)*v+3.*sn(d*4.+9.*v);
                self.dot(21.+9.*sn(4.*v+d)*v,y,1.9*(1.-v),0xfffc81ab);
            }
        }
    }
    fn blanket(&mut self,u:f32) {
        let a=sn(u*TAU*2.);
        self.line(-13.,14.,9.,14.,8.,7.,0xff8478bb);
        self.line(-12.,13.,9.,13.,7.5,6.,0xffbaafef);
        self.line(-13.,8.+a,-5.,9.+a,4.7,4.5,0xffb4a0e7);
        self.glitter(-11.,11.+a,0.91,W);self.glitter(-4.,16.,0.8,0xffffea96);
        self.glitter(3.,13.5,0.68,W);
        let x=13.+2.3*sn(u*TAU);
        let y= -22.+a;
        self.dot(11.,-9.,1.2,W);self.dot(13.,-12.,1.95,W);
        self.line(x-4.,y,x+4.,y,7.8,7.8,0xff988ad2);
        self.line(x-4.,y,x+4.,y,7.,7.,W);
        self.line(x-1.,y,x+4.,y,2.95,2.75,0xff53adc8);
        for f in [-1.,1.] {self.line(x-2.,y,x-6.,y+2.2*f,1.15,1.3,0xff2e7c96);}
        self.dot(x+4.,y-0.5,0.75,INK);
        self.glitter(-11.,-17.+a,1.,GOLD);
    }
}
