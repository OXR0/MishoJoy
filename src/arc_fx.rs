// Wheel-only charge. Idle turns and the studio's ordinary poses leave it at zero.
#[derive(Default,Clone,Copy)]
struct Charge {angle:f32,clock:f32,strength:f32,sign:f32,fade:f32}
impl Charge{
    fn spin(&mut self,dt:f32,now:u64,heat:f32,sign:f32,left:f32) {
        self.strength=(heat/5.3).clamp(0.,1.);
        self.angle+=sign*dt*(0.0053+0.0105*self.strength);
        if self.angle.abs()>TAU {self.angle-=TAU*self.angle.signum();}
        self.clock=(now%120000)as f32*0.001;
        self.sign=sign;
        let rate=(1.65+1.35*heat).min(10.);
        self.fade=smooth(left/(0.154*rate));
    }
}
// Core, cyan edge and cobalt aura. Premultiplied BGRA for a layered window.
// Alpha is kept below 255 so the opaque silhouette always wins.
fn ramp_bolt(f:f32)->[u32;96] {
    let mut lut=[0u32;96];
    for (i,p) in lut.iter_mut().enumerate() {
        let q=unsafe{sqrt(i as f64/95.) as f32};
        let hot=1.-smooth((q-0.04)*8.4);
        let cyan=1.-smooth((q-0.14)*4.6);
        let edge=1.-smooth((q-0.27)*3.1);
        let bloom=1.-smooth((q-0.25)*1.33);
        let alpha=(f*(194.*edge+60.*bloom)).clamp(0.,254.);
        let r=(alpha*(0.035+0.13*cyan+0.82*hot))as u32;
        let g=(alpha*(0.22+0.74*cyan+0.04*hot))as u32;
        *p=((alpha as u32)<<24)|(r<<16)|(g<<8)|alpha as u32;
    }
    lut
}
impl Canvas {
    // Distance to a finite stroke, evaluated only within its local bounds.
    // Selecting the brightest energy at a junction keeps the halo uniform.
    fn bolt_stroke(&mut self,start:Pt,end:Pt,size:f32,lut:&[u32;96]){
        let z=self.zoom;
        let (ax,ay)=(128.+z*start.0,128.+z*start.1);
        let (bx,by)=(128.+z*end.0,128.+z*end.1);
        let r=(size*z).max(0.5);
        let (dx,dy)=(bx-ax,by-ay);
        let norm=1./(dx*dx+dy*dy).max(0.0001);
        let (nx,ny)=(dx*norm,dy*norm);
        let scale=95./(r*r);
        let x0=((ax.min(bx)-r)as usize).min(S);
        let x1=((ax.max(bx)+r+1.)as usize).min(S);
        let y0=((ay.min(by)-r)as usize).min(S);
        let y1=((ay.max(by)+r+1.)as usize).min(S);
        for y in y0..y1 {
            let ry=y as f32-ay;
            let row=&mut self.data[y*S..y*S+S];
            for x in x0..x1{
                let rx=x as f32-ax;
                let t=(rx*nx+ry*ny).clamp(0.,1.);
                let (u,v)=(rx-dx*t,ry-dy*t);
                let idx=((u*u+v*v)*scale)as usize;
                if idx<96 {row[x]=row[x].max(lut[idx]);}
            }
        }
    }
    // A pair of swept, tapered bolts. The tips lead the wheel and the tails
    // follow its angular velocity, with gentle deviations along the path.
    fn arc_trail(&mut self,ch:Charge) {
        let speed=ch.strength;
        let head=ramp_bolt(ch.fade);
        let trail=ramp_bolt(ch.fade*(0.61+0.31*speed));
        let ember=ramp_bolt(ch.fade*(0.38+0.57*speed));
        for n in 0..2 {
            let side=n as f32;
            let phase=ch.angle+side*3.141593;
            let t=ch.clock*8.+side*2.3;
            let size=(0.87+0.15*speed)*(1.-side*0.16);
            let point=|u:f32,r:f32| {
                let a=phase-ch.sign*u;
                (r*cs(a),r*sn(a))
            };
            let sway=sn(t)*1.05;
            let lead=point(-0.18,18.);
            let knee=point(0.46,30.1+sway);
            let notch=point(0.32,23.3+sway);
            let elbow=point(0.98+0.045*sn(t*1.9),27.+1.2*cs(t));
            let root=point(0.86,21.4);
            let path=[lead,knee,notch,elbow,root];
            let sizes=[5.35,4.5,4.0,3.2];
            for j in 0..6 {
                let f=j as f32/6.;
                self.bolt_stroke(lerp(lead,knee,f),lerp(lead,knee,f+1./6.),size*(1.48+4.72*f),&head);
            }
            for j in 1..4 {
                self.bolt_stroke(path[j],path[j+1],sizes[j]*size,&head);
            }
            // Bright inner filament and thinner, longer outer wisp.
            let mut prev=root;
            let mut outer=elbow;
            for j in 1..=18 {
                let q=j as f32/18.;
                let p=point(0.86+q*(1.25+0.74*speed),21.4-q*3.4+0.48*sn(7.*q+t));
                self.bolt_stroke(prev,p,size*(3.6-2.78*q),&head);
                prev=p;
                let p=point(0.98+q*(0.67+0.71*speed),27.-q*4.4+cs(t+q*4.5));
                self.bolt_stroke(outer,p,size*(2.63-1.94*q),&trail);
                outer=p;
            }
            let spur=point(0.66,29.1+sway);
            self.bolt_stroke(knee,spur,2.64*size,&trail);
            self.bolt_stroke(spur,point(0.95,34.+0.89*cs(t)),1.98*size,&trail);
            for i in 0..4 {
                let f=i as f32;
                let h=frac(ch.clock*(1.18+f*0.106)+side*0.18+f*0.276);
                let e=sn(3.14159*h);
                if e<0.15 {continue;}
                let a=0.15+f*0.44+h*0.85;
                let r=27.4+h*6.5+1.1*cs(t+f);
                let p=point(a,r);
                let q=point(a+0.07+e*speed*0.16,r+1.);
                self.bolt_stroke(p,q,(1.65+0.49*speed)*e,&ember);
                if i==1 {
                    let p=point(a+0.68,30.+1.5*cs(t));
                    self.bolt_stroke((p.0-2.8*e,p.1),(p.0+2.8*e,p.1),1.8*e,&head);
                    self.bolt_stroke((p.0,p.1-4.*e),(p.0,p.1+4.*e),1.9*e,&head);
                }
            }
        }
    }
}
