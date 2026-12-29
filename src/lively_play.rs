static AUTOPLAY:AtomicBool=AtomicBool::new(true);
// Both overlays use the same break setting. Leave an extra second after input
// so a short pause in normal mouse use doesn't send Misho off to play.
static BREAK_MODE:AtomicUsize=AtomicUsize::new(0);
const BREAKS:[(&str,u64);3]=[("1-2 s",1000),("2-4 s",2000),("4-8 s",4000)];
fn play_delay(draw:u32,first:bool)->u64 {
    let min=BREAKS[BREAK_MODE.load(Relaxed)].1;
    min+draw as u64%(min+1)+if first {1000}else{0}
}
const EXPLORE:usize=26;
// Sleep participates in the same draw as the 16 cards. It is already available in Playground.
const RANDOM_TRICKS:[usize;17]=[HUG,KNEAD,BUBBLES,FRIEND,WAVE,DREAM,DAISY,BOX,BALL,MOUSE,MOTH,DOT,EXPLORE,GROOM,TWIRL,OIIA,SLEEP];
const CHOICES:&[usize]=RANDOM_TRICKS.split_at(RANDOM_TRICKS.len()-1).0;
const NEW_TRICKS:usize=7;
fn fresh_trick(pool:&[usize],recent:&mut [usize;3],random:u32)->usize{
    let mut choices=[0;RANDOM_TRICKS.len()];
    let recently_slept=recent.contains(&SLEEP)||recent.contains(&DREAM);
    let mut len=0;
    for &k in pool {
        if recent.contains(&k) || (recently_slept && matches!(k,SLEEP|DREAM)) {continue;}
        choices[len]=k;len+=1;
    }
    let k=choices[random as usize%len];
    *recent=[k,recent[0],recent[1]];
    k
}
static WHEEL_MODE:AtomicUsize=AtomicUsize::new(0);
static LIGHTNING:AtomicBool=AtomicBool::new(true);
static PERFORMING:AtomicUsize=AtomicUsize::new(0);
#[repr(C)]
struct Monitor {len:u32,screen:Rect,work:Rect,flags:u32}
#[link(name="user32",kind="raw-dylib")]
extern "system" {
    fn MonitorFromPoint(pt:P,flags:u32)->H;
    fn GetMonitorInfoW(h:H,info:*mut Monitor)->i32;
}
unsafe fn area(p:P,fallback:Rect)->Rect{
    let mut info=Monitor{len:core::mem::size_of::<Monitor>()as u32,screen:fallback,work:fallback,flags:0};
    if GetMonitorInfoW(MonitorFromPoint(p,2),&mut info)!=0 {info.work}else{fallback}
}
fn length(a:Pt,b:Pt)->f32{
    let x=a.0-b.0;let y=a.1-b.1;
    unsafe{sqrt((x*x+y*y)as f64)as f32}
}
fn to_point(q:Pt)->P {P{x:nearest(q.0),y:nearest(q.1)}}
fn plus(p:Pt,x:f32,y:f32)->Pt{(p.0+x,p.1+y)}
fn unit(q:Pt,b:Pt)->Pt{
    let n=length(q,b).max(0.001);((b.0-q.0)/n,(b.1-q.1)/n)
}
fn constrain(pt:Pt,r:Rect,pad:f32)->Pt{
    let x=pad.min((r.r-r.x).max(1)as f32*0.45);
    let y=pad.min((r.b-r.y).max(1)as f32*0.45);
    (pt.0.clamp(r.x as f32+x,r.r as f32-x),pt.1.clamp(r.y as f32+y,r.b as f32-y))
}
struct PlayFrame {body:Pt,anim:Anim,toy:Option<(Pt,Anim)>}
struct Play {
    rng:u32,kind:usize,start:u64,due:u64,requested:bool,
    recent:[usize;3],tempo:u64,ending:usize,rest:u64,arc:f32,hops:f32,
    home:Pt,first:Pt,second:Pt,sign:f32,scale:f32,
    bounds:Rect,lead:u64,exit:u64,back:Pt,
}
impl Play{
    fn new(seed:u64)->Self{
        let mut s=Self{rng:(seed as u32)|1,kind:0,start:0,due:0,requested:false,
            recent:[0;3],tempo:1000,ending:0,rest:900,arc:1.,hops:1.,home:(0.,0.),first:(0.,0.),second:(0.,0.),sign:1.,scale:1.,
            bounds:Rect::default(),lead:0,exit:0,back:(0.,0.)};
        s.reset(0);s
    }
    fn roll(&mut self,n:u32)->u32{
        let mut v=self.rng;v^=v<<13;v^=v>>17;v^=v<<5;self.rng=v;v%n
    }
    fn reset(&mut self,now:u64) {
        self.due=now+play_delay(self.roll(u32::MAX),true);
        self.kind=0;
    }
    fn pick(&mut self)->usize{
        // Fresh draw each time, excluding the three most recent performances.
        let draw=self.roll(u32::MAX);
        fresh_trick(&RANDOM_TRICKS,&mut self.recent,draw)
    }
    fn begin(&mut self,k:usize,now:u64,home:Pt,z:f32,bounds:Rect,asleep:bool) {
        self.kind=k;self.start=now;self.scale=z;self.bounds=bounds;self.home=home;
        if self.recent[0]!=k {self.recent=[k,self.recent[0],self.recent[1]];}
        self.lead=if asleep && k!=SLEEP {480+self.roll(340)as u64}else{0};
        self.tempo=865+self.roll(295)as u64;
        if k==SLEEP {
            self.exit=MS[LIE]+3200+self.roll(6201)as u64+MS[WAKE];
            self.back=home;self.ending=IDLE;self.rest=0;
            self.sign=if self.roll(2)==0{1.}else{-1.};
            return;
        }
        self.ending=[SIT,GROOM,WATCH,STRETCH,PET][self.roll(5)as usize];
        self.rest=610+self.roll(900)as u64;
        self.arc=(if self.roll(2)==0 {1.}else{-1.})*(0.46+self.roll(105)as f32*0.01);
        self.hops=0.69+0.01*self.roll(68)as f32;
        let center=((bounds.x+bounds.r)as f32*0.5,(bounds.y+bounds.b)as f32*0.5);
        let sx=if home.0<center.0 {1.}else{-1.};
        let sy=if home.1<center.1 {1.}else{-1.};
        self.sign=if matches!(k,TWIRL|OIIA|WAVE|BUBBLES|HUG|DREAM|KNEAD) {if self.roll(2)==0{1.}else{-1.}}else{sx};
        let width=(bounds.r-bounds.x)as f32;
        let height=(bounds.b-bounds.y)as f32;
        let dst=if k==EXPLORE{0.19+self.roll(22)as f32*0.01}else{0.085+self.roll(7)as f32*0.01};
        let distance=(width*dst).min(if k==EXPLORE{580.}else{275.}*z);
        let lift=(height*(0.06+self.roll(13)as f32*0.01)).min(if k==EXPLORE{240.}else{108.}*z);
        self.first=constrain(plus(home,distance*sx,lift*sy),bounds,43.*z);
        let extra=(width*(0.09+self.roll(13)as f32*0.01)).min(320.*z);
        let up=if self.roll(2)==1{-0.65}else{1.18};
        self.second=constrain(plus(self.first,extra*sx,up*lift*sy),bounds,45.*z);
        if length(self.first,self.second)<80.*z {
            self.second=constrain(plus(self.first,-extra*sx,100.*sy*z),bounds,43.*z);
        }
        let span=match k {HUG..=FRIEND=>special_ms(k),BOX=>4210,FEED=>2860,PET=>2380,DOT=>5950,OIIA=>2960,TWIRL=>2350,GROOM=>2530,EXPLORE=>8080,_=>6360};
        self.exit=span;
        self.back=match k {HUG..=DREAM|OIIA|TWIRL|GROOM|BOX|PET|FEED=>home,EXPLORE|DOT|FRIEND=>self.second,_=>self.contact(self.second,self.first)};
    }
    fn contact(&self,target:Pt,from:Pt)->Pt{
        let s=if target.0>=from.0{1.}else{-1.};
        plus(target,-16.*s*self.scale,-13.*self.scale)
    }
    fn stride(&self,a:Pt,b:Pt,t:f32,fast:bool,bow:f32,orange:bool)->(Pt,Anim){
        let z=self.scale;
        let dist=length(a,b);
        let d=unit(a,b);
        let s=smooth(t);
        let mut pos=lerp(a,b,s);
        let arc=sn(s*3.1415926)*bow*z*self.arc;
        pos=plus(pos,-arc*d.1,arc*d.0);
        let mut anim=frame(if fast{RUN}else{WALK},frac(s*dist/(z*if fast{85.}else{53.})),orange);
        anim.dir=if d.0>=0.{1.}else{-1.};
        anim.view=d.1.clamp(-0.86,0.86);
        (pos,anim)
    }
    fn swat(&self,from:Pt,target:Pt,t:f32,orange:bool)->Anim {
        let reach=unit(from,target);
        let mut a=frame(if reach.0>=0.{RIGHT}else{LEFT},t,orange);
        let f=beat(t,0.,0.32)*(1.-beat(t,0.58,1.));
        a.aim=Some(lerp((reach.0*6.,14.),((target.0-from.0)/self.scale,(target.1-from.1)/self.scale),f));
        a
    }
    fn at(&mut self,now:u64,orange:bool)->Option<PlayFrame>{
        if self.kind==0 {return None;}
        let age=now.saturating_sub(self.start);
        let z=self.scale;let d=self.sign;
        let (home,b,c)=(self.home,self.first,self.second);
        let mut toy=None;
        let elapsed=age.saturating_sub(self.lead)*1000/self.tempo;
        let t=elapsed as f32;
        let make=|k:usize,u:f32|{let mut a=frame(k,u,orange);a.dir=d;a};
        let (pos,mut a)=if age<self.lead {
            (home,make(WAKE,age as f32/self.lead as f32))
        }else if elapsed>=self.exit {
            let n=elapsed-self.exit;
            let ret=if length(self.back,home)<2.{0}else{(length(self.back,home)/(0.35*z)).clamp(730.,3120.)as u64};
            if n<ret {self.stride(self.back,home,n as f32/ret as f32,true,23.,orange)}
            else if n-ret<self.rest {(home,make(self.ending,(n-ret)as f32/self.rest as f32))}
            else {
                self.kind=0;
                self.due=now+play_delay(self.roll(u32::MAX),false);
                return None;
            }
        }else if self.kind==SLEEP {
            let wake=self.exit-MS[WAKE];
            let pose=if elapsed<MS[LIE] {make(LIE,t/MS[LIE]as f32)}
                else if elapsed<wake {make(SLEEP,cycle(elapsed-MS[LIE],SLEEP))}
                else {make(WAKE,(elapsed-wake)as f32/MS[WAKE]as f32)};
            (home,pose)
        }else if self.kind==FRIEND {
            let duo=|t:f32|->(Pt,Anim){
                if t<1900. {self.stride(home,b,t/1900.,false,26.,orange)}
                else if t<2870. {(b,make(WATCH,(t-1900.)/970.))}
                else if t<4660. {self.stride(b,c,(t-2870.)/1790.,true,-24.,orange)}
                else {(c,make(PET,((t-4660.)/2240.).clamp(0.,1.)))}
            };
            let (at,main)=duo(t);
            let (mut baby,mut kitten)=duo((t-270.).max(0.));
            let fade=beat(t,70.,550.)*(1.-beat(t,6330.,6890.));
            let cuddle=beat(t,4660.,5320.);
            let behind=-(if c.0<(self.bounds.x+self.bounds.r)as f32*0.5 {-1.}else{1.});
            let gap=mix(-d*38.,behind*25.,cuddle)*z;
            baby=plus(baby,gap,z*(10.-7.*sn(t*0.014).abs()*(1.-cuddle)));
            if t>4770. {kitten=make(WAVE,((t-4770.)/2130.).min(1.));kitten.dir=behind;}
            kitten.orange=!orange;kitten.gear=1;kitten.size=z*0.67*fade;
            if fade>0.08 {toy=Some((constrain(baby,self.bounds,25.*z),kitten));}
            (at,main)
        }else if self.kind==DOT {
            let side=if home.1<(self.bounds.y+self.bounds.b) as f32*0.5 {1.}else{-1.};
            let third=constrain(plus(home,42.*d*z,155.*side*z),self.bounds,45.*z);
            let (from,to,birth,span)=if t<1780. {(home,b,0.,1780.)}else if t<3730. {(b,third,1780.,1950.)}else{(third,c,3730.,2220.)};
            let u=(t-birth)/span;
            let aim=unit(from,to);
            let goal=plus(to,(if aim.0>0.{15.}else{-15.})*z,14.*z);
            let mark=lerp(plus(from,aim.0*18.*z,13.*z),goal,beat(u,0.015,0.35));
            let wiggle=sn(t*0.022)*(1.-beat(u,0.44,0.78))*5.*z;
            let mut spot=make(DOT,u);spot.size=z;
            if u<0.91 {toy=Some((constrain(plus(mark,wiggle,-wiggle*0.6),self.bounds,8.*z),spot));}
            if u<0.27 {
                let mut stalk=make(STALK,u/0.27);stalk.dir=if aim.0>0.{1.}else{-1.};(from,stalk)
            }else if u<0.8 {self.stride(from,to,(u-0.27)/0.53,true,11.,orange)}
            else {(to,self.swat(to,goal,(u-0.8)/0.2,orange))}
        }else if matches!(self.kind,FEED|PET|BOX) || special(self.kind) {
            (home,make(self.kind,t/self.exit as f32))
        }else if self.kind==TWIRL{
            let u=t/self.exit as f32;let theta=turn_amount(TWIRL,u)*TAU;
            let radius=19.*self.hops*z*sn(u*3.1415926);
            (plus(home,-d*cs(theta)*radius,0.58*radius*sn(theta)),make(TWIRL,u))
        }else if self.kind==OIIA || self.kind==GROOM {
            (home,make(self.kind,t/self.exit as f32))
        }else if self.kind==EXPLORE{
            if t<1950. {self.stride(home,b,t/1950.,false,29.,orange)}
            else if t<3020. {(b,make(LOAD,(t-1950.)/1070.))}
            else if t<4560. {self.stride(b,c,(t-3020.)/1540.,false,-12.,orange)}
            else if t<6670. {(c,make(GROOM,(t-4560.)/2110.))}
            else {(c,make(STRETCH,(t-6670.)/1410.))}
        }else{
            let k=self.kind;
            let first=self.contact(b,home);let second=self.contact(c,b);
            let s=unit(home,b);
            let near=plus(first,-s.0*63.*z,-s.1*63.*z);
            let mut object:Pt;
            let mut rot=t*0.003;
            if t<2860. {
                let sway=1.-beat(t,1500.,2760.);
                if k==MOTH {object=plus(b,24.*z*sn(t*0.004)*sway,-z*(22.+18.*cs(t*0.007))*sway);}
                else if k==MOUSE {object=plus(b,d*sn(t*0.009)*z*9.*sway,4.*z*cs(t*0.009)*sway);}
                else {object=plus(b, -d*55.*z*(1.-beat(t,0.,1380.)),0.);}
            } else {
                let f=((t-2860.)/1810.).clamp(0.,1.);
                let q=1.-(1.-f)*(1.-f);
                object=lerp(b,c,q);
                if k==BALL {
                    object.1-=z*sn(f*3.14159*3.).abs()*(1.-f)*70.;
                    rot+=length(b,c)*q/(6.6*z);
                }else if k==MOUSE{
                    object.1+=sn(q*TAU*1.8)*sn(q*3.14159)*24.*z;
                }else{
                    object.1-=z*sn(q*3.14159)*(43.+23.*sn(q*TAU*2.));
                }
            }
            let grow=beat(t,0.,230.)*(1.-beat(t,5290.,5740.));
            if grow>0.05 {
                let mut obj=make(k,rot);obj.size=z*grow;
                let fixed=constrain(object,self.bounds,16.*z);
                toy=Some((fixed,obj));
            }
            if t<840. {(home,make(STALK,t/840.))}
            else if t<2000. {self.stride(home,near,(t-840.)/1160.,false,-11.,orange)}
            else if t<2310. {(near,make(STALK,(t-2000.)/310.))}
            else if t<2700. {
                let u=(t-2310.)/390.;
                (plus(lerp(near,first,u),0.,-31.*self.hops*z*4.*u*(1.-u)),make(POUNCE,u))
            }else if t<3200. {(first,self.swat(first,b,(t-2700.)/500.,orange))}
            else if t<3590. {(first,make(STALK,(t-3200.)/390.))}
            else if t<4760. {self.stride(first,second,(t-3590.)/1170.,true,9.,orange)}
            else if t<5540. {(second,self.swat(second,c,(t-4760.)/780.,orange))}
            else {(second,make(PURR,(t-5540.)/820.))}
        };
        a.size=z;
        let body=constrain(pos,self.bounds,if special(a.kind)||matches!(a.kind,PURR|FEED|PET|BOX) {38.*z}else{30.*z});
        Some(PlayFrame{body,anim:a,toy})
    }
}

// Keep one direction and one style for an entire wheel gesture.
struct ScrollStyle {last:Option<u64>,index:usize}
impl ScrollStyle {
    fn new()->Self{Self{last:None,index:0}}
    fn apply(&mut self,a:&mut Anim,now:u64,delta:i32,spinning:bool,play:&mut Play){
        if delta!=0 {
            if !spinning && self.last.map_or(true,|start|now-start>=550) {
                let mode=WHEEL_MODE.load(Relaxed);
                self.index=if mode!=0 {mode-1}
                    else if self.last.is_none(){play.roll(3) as usize}
                    else{(self.index+1+play.roll(2) as usize)%3};
            }
            self.last=Some(now);
        }
        if a.kind==ROLL && self.index!=0 {
            a.kind=if self.index==1{TWIRL}else{OIIA};
            a.dir=1.;
        }
    }
}
