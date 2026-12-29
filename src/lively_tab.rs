const CARD_W:i32=173;
const CARD_H:i32=83;
fn card(i:usize)->(i32,i32){(20+182*(i as i32%4),120+91*(i as i32/4))}
fn break_x(i:usize)->i32{490+i as i32*85}
fn wheel_x(i:usize)->i32{118+i as i32*110}
impl Panel {
    unsafe fn tricks(&self,now:u64,orange:bool){
        self.label("Tricks",22,72,98,39,2,BLACK,false);
        self.label("Pick a trick and hold the mouse still.",113,74,273,35,0,MUTED,false);
        self.label("Breaks",416,74,66,35,1,BLACK,true);
        let pace=BREAK_MODE.load(Relaxed);
        for (i,(label,_)) in BREAKS.iter().enumerate(){
            self.button(label,break_x(i),76,78,32,pace==i);
        }
        let playing=PERFORMING.load(Relaxed);
        for (i,k) in CHOICES.iter().copied().enumerate(){
            let (x,y)=card(i);
            let over=within(self.hover,x,y,CARD_W,CARD_H);
            let active=playing==k;
            let colors=[0xffe6da,0xeee7fb,0xdaf0f5,0xffedd1,0xffdee7,0xe6e6fa,0xe2efdc,0xf4e6d5];
            let bg=if active {YELLOW}else if over {0xffe0a1}else if i<NEW_TRICKS {colors[i]}else{WHITE};
            self.rect(x,y,CARD_W,CARD_H,15,bg);
            let kind=match k{
                FRIEND=>PET,EXPLORE=>WALK,MOTH|MOUSE|BALL=>STALK,DOT=>RIGHT,
                _=>k
            };
            let duration=if special(k){special_ms(k)}else if k==OIIA{2960}else if k==TWIRL{2350}else{1960};
            let q=if active || over {(now%duration)as f32/duration as f32}else{
                match k {WAVE=>0.42,HUG=>0.53,BUBBLES=>0.21,FRIEND=>0.31,BOX=>0.74,DREAM=>0.23,TWIRL=>0.38,OIIA=>0.5,_=>0.34}
            };
            let mut a=frame(kind,q,orange);a.dir=1.;
            if k==DOT {a.aim=Some((21.,-4.));}
            let cx=x+if matches!(k,FRIEND|BALL|MOTH|MOUSE){32}else{42};
            self.sprite(cx,y+43,if k==FRIEND{83}else{95},a);
            if k==FRIEND {
                let mut kitten=frame(WAVE,q,!orange);kitten.gear=1;kitten.dir=1.;
                self.sprite(x+60,y+52,53,kitten);
            }
            if matches!(k,BALL|MOUSE|MOTH|DOT){
                let mut obj=frame(k,q*6.,!orange);obj.dir=-1.;
                self.sprite(x+67,y+if k==MOTH{31}else if k==DOT{39}else{57},83,obj);
            }
            let name=match k{
                BALL=>"Yarn hunt",MOUSE=>"Toy mouse",DOT=>"Laser tag",MOTH=>"Butterfly",OIIA=>"Oiia spin",_=>NAMES[k]
            };
            self.label(name,x+78,y+23,94,27,1,BLACK,true);
            self.label(if active{"Playing"}else if i<NEW_TRICKS{"New"}else{"Play"},x+76,y+47,98,17,3,if i<NEW_TRICKS&&!active{0x834b4d}else{MUTED},true);
        }
        self.rect(20,491,719,1,0,LIGHT);
        self.label("Wheel",25,501,86,38,1,BLACK,false);
        let mode=WHEEL_MODE.load(Relaxed);
        for (i,label) in ["Random","Roll","Tail chase","Oiia"].iter().enumerate(){
            self.button(label,wheel_x(i),503,104,35,mode==i);
        }
        let lights=LIGHTNING.load(Relaxed);
        self.button(if lights{"Lightning on"}else{"Lightning off"},580,503,156,35,lights);
        self.label("Lightning only appears during Roll.",118,539,550,21,0,MUTED,false);
    }
    fn tricks_input(&self,p:P)->usize{
        for i in 0..BREAKS.len(){
            if within(p,break_x(i),76,78,32){BREAK_MODE.store(i,Relaxed);return 0;}
        }
        for i in 0..CHOICES.len(){
            let (x,y)=card(i);
            if within(p,x,y,CARD_W,CARD_H){return 100+i;}
        }
        for i in 0..4{
            if within(p,wheel_x(i),503,104,35){WHEEL_MODE.store(i,Relaxed);return 0;}
        }
        if within(p,580,503,156,35){return 13;}
        0
    }
}
