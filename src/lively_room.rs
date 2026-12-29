static OVER_ROOM:AtomicBool=AtomicBool::new(false);
const TOOLS:[usize;4]=[PET,FEED,BOX,DOT];
const WARDROBE:[&str;5]=["Classic","Bow tie","Bell","Crown","Sprout"];
struct Room {seed:u32,next:u64,recent:[usize;3],tempo:u64,pos:Pt,pace:f32,face:f32,action:usize,since:u64,chase:bool}
impl Room {
    fn new()->Self{Self{seed:unsafe{stamp()as u32}|1,next:0,recent:[0;3],tempo:1000,pos:(375.,248.),pace:0.,face:1.,action:WATCH,since:0,chase:false}}
    fn random(&mut self,n:u32)->u32{
        self.seed^=self.seed<<13;self.seed^=self.seed>>17;self.seed^=self.seed<<5;self.seed%n
    }
    fn surprise(&mut self,now:u64){
        let draw=self.random(u32::MAX);
        let k=fresh_trick(&CHOICES[..NEW_TRICKS],&mut self.recent,draw);
        self.begin(k,now);
    }
    fn begin(&mut self,k:usize,now:u64){
        self.next=if k==WATCH {now+play_delay(self.random(u32::MAX),false)}else{0};
        self.tempo=if (HUG..=FRIEND).contains(&k){880+self.random(245)as u64}else{1000};
        self.action=k;self.since=now;self.chase=false;
    }
    fn tick(&mut self,now:u64,dt:f32,pt:P,orange:bool)->Anim{
        if self.action==WATCH && self.next==0 {self.next=now+play_delay(self.random(u32::MAX),true);}
        if self.action==WATCH && now>=self.next && AUTOPLAY.load(Relaxed) && !self.chase {self.surprise(now);}
        let mut d=(now.saturating_sub(self.since)*1000/self.tempo)as f32;
        let duration=match self.action {HUG..=FRIEND=>special_ms(self.action)as f32,PET=>2380.,FEED=>2860.,BOX=>4210.,_=>3300.};
        // Start the break when the current performance actually finishes.
        if d>=duration && !matches!(self.action,DOT|WATCH) {self.begin(WATCH,now);d=0.;}
        let k=self.action;
        if self.chase {
            let loc=(pt.x.clamp(70,690)as f32,pt.y.clamp(165,302)as f32);
            let delta=length(self.pos,loc);
            let dx=loc.0-self.pos.0;
            if dx.abs()>14. {self.face=if dx<0. {-1.}else{1.};}
            if delta>58. {
                let step=(dt*0.62).min(delta-49.);
                self.pos=lerp(self.pos,loc,step/delta);
                self.pace=frac(self.pace+step/119.);
                let mut a=frame(if delta>144.{RUN}else{WALK},self.pace,orange);
                a.view=((loc.1-self.pos.1)/delta).clamp(-0.75,0.75);
                a.dir=self.face;
                return a;
            }else{
                let mut a=frame(if self.face>0.{RIGHT}else{LEFT},frac(d/535.),orange);
                a.aim=Some(((loc.0-self.pos.0)/2.6,(loc.1-self.pos.1)/2.6));
                return a;
            }
        }
        if length(self.pos,(375.,248.))>2.0 {
            let step=(dt*0.34).min(length(self.pos,(375.,248.)));
            let mut a=frame(WALK,self.pace,orange);
            a.dir=if self.pos.0>375.{-1.}else{1.};
            self.pace=frac(self.pace+step/116.);
            self.pos=lerp(self.pos,(375.,248.),step/length(self.pos,(375.,248.)));
            return a;
        }
        if k==FRIEND {
            let mut a=frame(if (2360.0..4960.0).contains(&d){PET}else{WATCH},frac(d/2610.),orange);
            a.dir=1.;a.view=0.91;
            return a;
        }
        let mut a=frame(if k==DOT{WATCH}else{k},frac(d/duration),orange);
        a.dir=1.;
        a.view=if a.kind==WATCH {((pt.x as f32-375.)/185.).clamp(-1.,1.)}else{0.25};
        a
    }
}
impl Panel {
    unsafe fn room_input(&mut self,p:P,now:u64){
        for i in 0..4 {
            if within(p,22+180*i as i32,376,174,42){
                let k=if i==3 && self.room.action==DOT {WATCH}else{TOOLS[i]};
                self.room.begin(k,now);
                return;
            }
        }
        for i in 0..5{
            if within(p,22+i*144,461,138,92) {
                equip(i as usize);
                self.room.begin(WATCH,now);
                return;
            }
        }
        if within(p,19,78,722,280){
            if self.room.action==DOT || length(self.room.pos,(p.x as f32,p.y as f32))>82. {
                self.room.begin(DOT,now);self.room.chase=true;
                self.grab(5,0.,0.,p,now);
            }else{self.room.begin(PET,now);}
        }
    }
    unsafe fn cat_room(&mut self,now:u64,dt:f32,orange:bool){
        if self.room.chase && self.thing!=5{self.room.begin(WATCH,now);}
        let a=self.room.tick(now,dt,self.hover,orange);
        let cream=0xfff9ef;
        self.rect(18,78,724,284,20,0xf5e4cc);
        // Window, morning light, drifting clouds and a distant neighborhood.
        self.rect(62,109,145,126,10,0xe2bf98);
        self.rect(62,104,145,126,10,cream);
        self.rect(69,111,131,113,5,0xbce4ed);
        self.rect(153,126,28,28,14,0xffd264);
        let c=83+(sn(now as f32*0.00035)*10.)as i32;
        self.rect(c,148,57,10,6,WHITE);self.rect(c+13,134,22,22,11,WHITE);self.rect(c+31,141,14,13,7,WHITE);
        for (j,h) in [24,36,28,44,18,23].iter().enumerate(){
            let x=69+(j as i32)*22;
            self.rect(x,224-h,20,*h,2,if j%2==0{0x8ebaba}else{0x78a5ad});
            self.rect(x+5,229-h,5,6,1,0xffecbd);
        }
        self.rect(131,110,6,114,0,cream);self.rect(69,165,131,5,0,cream);
        self.rect(52,226,166,9,5,0xfffaf1);
        // Floor and rug.
        self.rect(18,256,724,106,20,0xe6bb8e);
        self.rect(18,256,724,35,0,0xe6bb8e);
        self.rect(18,252,724,8,1,cream);
        for j in 0..3 {self.rect(25,282+j*31,710,1,0,0xdcae82);}
        self.rect(197,266,365,65,33,0x6fa6a4);
        self.rect(197,261,365,65,33,0x8cc9c5);
        self.rect(208,267,343,51,26,0xc0e4cf);
        self.rect(213,270,333,45,22,0x8cc9c5);
        // Leaves and a terracotta plant pot.
        self.rect(599,289,88,9,5,0xd4a379);
        for (x,y,w,h,color) in [(642,158,6,95,0x477c63),(621,185,5,52,0x477c63),(663,189,5,60,0x477c63),(605,158,28,56,0x589271),(647,169,42,42,0x80af74),(630,126,30,58,0x3c8064),(584,195,47,26,0x94ba73),(658,211,45,22,0x579a70)] {
            self.rect(x,y,w,h,w.min(h)/2,color);
        }
        self.rect(611,235,69,57,13,0xc6684b);self.rect(606,232,79,15,6,0xe88058);
        for i in 0..4 {self.rect(623+13*i,253,4,28,2,0xe99369);}
        let w=if self.room.chase {207}else{246};
        self.sprite(nearest(self.room.pos.0),nearest(self.room.pos.1),w,a);
        if self.room.action==FRIEND {
            let d=(now.saturating_sub(self.room.since)*1000/self.room.tempo)as f32;
            let join=beat(d,0.,2150.)*(1.-beat(d,4960.,6900.));
            let moving=join<0.998;
            let x=nearest(568.-join*135.);
            let y=nearest(266.-if moving{7.*sn(join*13.).abs()}else{0.});
            let size=nearest(158.*beat(join,0.,0.17));
            let mut kit=if moving{frame(WALK,frac(join*3.),!orange)}else{frame(WAVE,((d-2100.)/2950.).clamp(0.,1.),!orange)};
            kit.dir=if d>4960. {1.}else{-1.};kit.gear=1;
            if size>4{self.sprite(x,y,size,kit);}
        }
        if self.room.chase {
            self.sprite(self.hover.x.clamp(70,690),self.hover.y.clamp(165,302),148,frame(DOT,0.,orange));
        }
        self.label(if self.room.action==DOT{"Hold and drag the red dot to play"}else{"Pet Misho or drag the laser on the rug"},112,84,538,30,1,0x70553b,true);
        for i in 0..4{
            let x=22+180*i as i32;
            let active=self.room.action==TOOLS[i];
            let s=["Head rubs","Feed a fish","Peekaboo","Laser"][i];
            self.button(if i==3&&active {"Stop laser"}else{s},x,376,174,42,active);
        }
        self.label("Accessories",23,426,214,28,1,BLACK,false);
        self.label("Applies to your desktop cat",447,426,292,28,0,MUTED,false);
        for i in 0..5 {
            let x=22+144*i as i32;
            let over=within(self.hover,x,461,138,92);
            let on=i==selected();
            self.rect(x,461,138,92,14,if on{YELLOW}else if over{0xffdf9c}else{WHITE});
            if on {self.rect(x+3,464,132,86,12,0xffefc3);}
            let mut mini=frame(WATCH,0.22,orange);mini.gear=i;
            self.sprite(x+69,498,90,mini);self.label(WARDROBE[i],x,524,138,23,3,BLACK,true);
        }
    }
}
