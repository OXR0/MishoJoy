#[link(name="kernel32",kind="raw-dylib")]
extern "system" {
 fn CreateFileW(file:*const u16,access:u32,share:u32,attr:H,creation:u32,flags:u32,template:H)->H;
 fn WriteFile(h:H,data:*const u8,n:u32,w:*mut u32,o:H)->i32;
 fn CloseHandle(h:H)->i32;
}
unsafe fn dump(p:&Panel,file:&str){
 GdiFlush();
 let h=CreateFileW(wide::<100>(file).as_ptr(),0x40000000,0,0,2,0x80,0);
 let mut wrote=0;
 if WriteFile(h,p.back.raw as *const u8,(WIDTH*HEIGHT*4)as u32,&mut wrote,0)==0 {ExitProcess(6);}
 CloseHandle(h);
}
#[no_mangle] pub unsafe extern "system" fn entry()->!{
 SetProcessDPIAware();
 let inst=GetModuleHandleW(0);register(inst);
 let mut p=Panel::new(inst);
 if p.tab!=3 {ExitProcess(205);}
 p.input(0x201,P{x:390,y:29},200);
 if p.tab!=0 {ExitProcess(206);}
 p.draw(500,false,false,false,IDLE);dump(&p,"work/play.raw");
 p.input(0x201,P{x:520,y:33},501);
 p.draw(761,true,false,false,WALK);dump(&p,"work/sheet.raw");
 p.input(0x201,P{x:61,y:98},762);
 if !p.detail || p.sel!=0 {ExitProcess(9);}
 p.input(0x201,P{x:660,y:26},766);p.sel=WALK;p.at=0.25;
 p.draw(900,false,false,false,WALK);dump(&p,"work/studio.raw");
 p.input(0x201,P{x:629,y:100},920);p.sel=PURR;p.at=0.34;
 p.draw(970,false,false,false,WALK);dump(&p,"work/rig.raw");
 p.tab=0;
 p.input(0x201,P{x:530,y:270},997);p.input(0x200,P{x:300,y:220},1040);p.input(0x202,P{x:300,y:220},1041);
 if p.ball.0>310.||p.thing!=0 {ExitProcess(10);}
 p.input(0x204,P{x:668,y:118},1100);p.input(0x201,P{x:p.menu.x+20,y:p.menu.y+70},1130);
 if p.copies!=2{ExitProcess(11);}
 let mut clipped=0;
 for orange in [false,true] {
  for k in 0..18 {
   for i in 0..FRAMES[k]{
    let mut a=frame(k,i as f32/FRAMES[k]as f32,orange);a.size=1.54;
    p.tile.render(a);
    let img=&*p.tile.raw;
    if !img.iter().any(|c|*c>>24==255){ExitProcess(15);}
    if img.iter().enumerate().any(|(n,c)|*c!=0&&(n%128==0||n%128==127||n<128||n>=127*128)){clipped|=1<<k;}
   }
  }
 }
 if clipped!=0 {ExitProcess(1000+clipped);}
 for (i,k) in [(0,LEFT),(1,RIGHT),(2,BOTH),(3,LOAD),(4,MEOW),(5,DRAG),(6,SIT),(7,WAKE)] {
   let mut m=Motion::new();
   if i==7{m.prev=SLEEP;}
   let a=m.tick(8100,8,(i==7)as i32,0,0,if i<3{k}else{0},0,i==5,i==3,i==4,false);
   if a.kind!=k {ExitProcess(20+i);}
 }
 for sign in [-1,1]{
   let mut peak=0.;
   for ms in [640,128,40]{
    let mut m=Motion::new();let mut high=0f32;let mut dizzy=false;
    for j in 1..510{
        let a=m.tick(j*8,8,0,0,if (8*j-8)%ms==0 && j<160 {sign*120}else{0},0,0,false,false,false,false);
        high=high.max(m.heat);dizzy|=a.kind==DIZZY;
        if a.kind==ROLL && a.angle*sign as f32>0. {ExitProcess(32);}
    }
    if high<=peak||m.left!=0.||dizzy!=(ms==40){ExitProcess(33);}peak=high;
   }
 }
 for d in [3,13]{
  let mut m=Motion::new();let mut k=0;
  for j in 0..40{
   k=m.tick(8*j+8,8,if (j/10)%2==0{d}else{-d},0,0,0,0,false,false,false,false).kind;
  }
  if k!=if d==3{PURR}else{FALL}{ExitProcess(35);}
 }
 let area=Rect{x:-1920,y:-360,r:1920,b:1080};
 for target in [P{x:-1920,y:-360},P{x:-1920,y:1079},P{x:1919,y:-360},P{x:1919,y:1079},P{x:-50,y:660},P{x:0,y:0},P{x:1870,y:488},P{x:620,y:-344}]{
    let hit=unpack(pack(target));
    if (target.x,target.y)!=(hit.x,hit.y){ExitProcess(60);}
    for k in [LEFT,RIGHT,BOTH,DRAG] {
     for z in [0.86,1.21,1.54]{
      for dir in 0..8 {
        let f=dir as f32*TAU/8.;
        let previous=(hit.x as f32-200.*cs(f),hit.y as f32-200.*sn(f));
        let mut a=frame(k,dir as f32/8.,dir%2==0);a.size=z;
        let body=pose_at(&mut a,previous,hit,area);
        let (x,y)=a.aim.unwrap();
        if nearest(x*z)+body.x!=hit.x || nearest(y*z)+body.y!=hit.y {ExitProcess(61);}
        let (i,j)=(hit.x-body.x+64,hit.y-body.y+64);
        if !(0..128).contains(&i)||!(0..128).contains(&j) {ExitProcess(62);}
        p.tile.render(a);
        if (&*p.tile.raw)[(j*128+i)as usize]!=GOLD{ExitProcess(63);}
      }
     }
    }
 }
 p.rect(0,0,760,620,0,PAPER);
 for n in 0..9 {
    let x=126+(n%3)*250;let y=99+(n/3)*206;
    let mut a=frame([LEFT,RIGHT,BOTH][n as usize%3],0.25,n%2==0);a.size=1.61;
    let hit=P{x:600,y:400};
    let f=n as f32*TAU/9.;
    let center=pose_at(&mut a,(600.-80.*cs(f),400.-80.*sn(f)),hit,area);
    p.sprite(x,y,203,a);
    let tx=x+nearest((hit.x-center.x)as f32*203./128.);
    let ty=y+nearest((hit.y-center.y)as f32*203./128.);
    p.rect(tx-1,ty-1,3,3,1,0xf9345a);
 }
 dump(&p,"work/aim.raw");
 if p.input(0x201,P{x:72,y:590},1200)!=8 || p.input(0x201,P{x:188,y:590},1220)!=9 {ExitProcess(68);}
 let mut roamer=Play::new(1732783);
 let mut style=ScrollStyle::new();
 let mut mask=0u32;
 let mut old=0;
 for burst in 0..50 {
    let mut a=frame(ROLL,0.22,false);a.angle= -1.7;
    style.apply(&mut a,burst*1700,120,false,&mut roamer);
    let k=a.kind;
    if k==old{ExitProcess(76);}
    old=k;mask|=1<<k;
    for j in 1..10{
       let mut b=frame(ROLL,0.1,true);b.angle=2.6;
       style.apply(&mut b,burst*1700+j*100,-120,true,&mut roamer);
       if b.kind!=k || b.angle!=2.6{ExitProcess(77);}
    }
 }
 if mask.count_ones()!=3{ExitProcess(78);}
 let mut seen=0u64;
 let mut prior=[0usize;3];
 let mut naps=0u32;
 let mut min_nap=u64::MAX;
 let mut max_nap=0u64;
 for _ in 0..10000 {
    let k=roamer.pick();
    if prior.contains(&k){ExitProcess(70);}
    if matches!(k,SLEEP|DREAM) && (prior.contains(&SLEEP)||prior.contains(&DREAM)){ExitProcess(301);}
    if k==SLEEP {
        naps+=1;
        roamer.begin(k,0,(500.,400.),1.21,area,false);
        min_nap=min_nap.min(roamer.exit);
        max_nap=max_nap.max(roamer.exit);
    }
    prior=[k,prior[0],prior[1]];
    seen|=1u64<<k;
 }
 if seen.count_ones() as usize!=RANDOM_TRICKS.len(){ExitProcess(79);}
 if naps<300 || naps>850 || max_nap-min_nap<4500 {ExitProcess(302);}
 let stats=[naps as u64,min_nap,max_nap];
 let out=CreateFileW(wide::<100>("work/lively_counts.dat").as_ptr(),0x40000000,0,0,2,0x80,0);
 let mut sent=0;
 if WriteFile(out,stats.as_ptr() as *const u8,24,&mut sent,0)==0{ExitProcess(303);}
 CloseHandle(out);
 for pose in [SIT,WATCH,IDLE]{
    let mut m=Motion::new();m.rest_pose=pose;
    for now in [5000,8200,22000,88000,1000000]{
       if m.tick(now,10,0,0,0,0,0,false,false,false,false).kind!=pose {ExitProcess(304);}
    }
 }
 let mut sitting=Motion::new();let mut prev_signature=0u64;
 for i in 0..50{
    let mut anim=sitting.tick(3500+100*i,100,0,0,0,0,0,false,false,false,false);
    anim.size=1.54;
    if anim.kind!=SIT || anim.progress<1. {ExitProcess(310);}
    p.tile.render(anim);
    let px=&*p.tile.raw;
    let signature=px.iter().fold(0u64,|s,&v|s.wrapping_mul(31).wrapping_add(v as u64));
    if i>0 && prev_signature==signature{ExitProcess(311);}
    prev_signature=signature;
    if px.iter().enumerate().any(|(n,c)|*c!=0&&(n%128==0||n%128==127||n<128||n>=127*128)){ExitProcess(312);}
 }
 let mut firsts=0u32;
 for i in 0..60{
    let mut seed=Play::new(i*12391+93);
    let mut a=frame(ROLL,0.2,false);
    ScrollStyle::new().apply(&mut a,800,120,false,&mut seed);
    firsts|=1<<a.kind;
 }
 if firsts.count_ones()!=3{ExitProcess(81);}
 p.input(0x201,P{x:172,y:30},1420);
 if p.tab!=4{ExitProcess(82);}
 if BREAK_MODE.load(Relaxed)!=0 {ExitProcess(313);}
 for mode in [1,2,0] {
    p.input(0x201,P{x:break_x(mode)+37,y:92},1560);
    if BREAK_MODE.load(Relaxed)!=mode{ExitProcess(314);}
    let delay=[1000,2000,4000][mode];
    let mut min=u64::MAX;let mut max=0;
    let mut test=Play::new(8461537);
    let mut room=Room::new();
    room.tick(100,32.,P::default(),false);
    if room.next<1100+delay||room.next>1100+delay*2 {ExitProcess(315);}
    for j in 0..1000 {
        test.reset(1000);
        if test.due<2000+delay||test.due>2000+delay*2{ExitProcess(316);}
        let k=test.pick();
        test.begin(k,1000,(300.,400.),1.21,area,false);
        if test.at(21000,false).is_some(){ExitProcess(317);}
        let after=test.due-21000;
        if !(delay..=delay*2).contains(&after){ExitProcess(318);}
        min=min.min(after);max=max.max(after);
        room.surprise(0);
        room.tick(10000,32.,P::default(),false);
        if room.action!=WATCH||room.next<10000+delay||room.next>10000+2*delay{ExitProcess(319);}
        room.tick(room.next-1,32.,P::default(),false);
        if room.action!=WATCH{ExitProcess(320);}
        room.tick(room.next,32.,P::default(),j%2==0);
        if room.action==WATCH{ExitProcess(321);}
    }
    if max-min < delay*9/10 {ExitProcess(322);}
 }
 p.draw(1680,false,false,false,IDLE);dump(&p,"work/livelytab.raw");
 for i in 0..CHOICES.len(){
    let (x,y)=card(i);
    if p.input(0x201,P{x:x+31,y:y+32},1780)!=100+i{ExitProcess(83);}
 }
 for mode in [1,2,3,0]{
    p.input(0x201,P{x:wheel_x(mode)+25,y:519},1850);
    if WHEEL_MODE.load(Relaxed)!=mode{ExitProcess(84);}
    let mut a=frame(ROLL,0.2,false);
    ScrollStyle::new().apply(&mut a,2300,-120,false,&mut roamer);
    if mode!=0 && a.kind!=[IDLE,ROLL,TWIRL,OIIA][mode]{ExitProcess(85);}
 }
 if p.input(0x201,P{x:602,y:523},1880)!=13{ExitProcess(86);}
 for bounds in [Rect{x:-1280,y:-474,r:0,b:244},Rect{x:0,y:0,r:1920,b:1024},Rect{x:0,y:0,r:620,b:442}]{
    for k in RANDOM_TRICKS.iter().copied().chain([FEED,PET].iter().copied()) {
        for z in [0.86,1.21,1.54] {
            for i in 0..5 {
                let x=if i==4 {(bounds.x+bounds.r)/2}else if i%2==0{bounds.x+13}else{bounds.r-13};
                let y=if i==4 {(bounds.y+bounds.b)/2}else if i<2{bounds.y+6}else{bounds.b-6};
                let home=(x as f32,y as f32);
                roamer.begin(k,0,home,z,bounds,i%2==0);
                let mut found=false;
                let mut nap_stage=0;
                for t in (0..21000).step_by(20){
                    if let Some(pic)=roamer.at(t,true) {
                        if k==SLEEP {
                            let stage=match pic.anim.kind {LIE=>1,SLEEP=>2,WAKE=>3,_=>0};
                            if stage==0 || stage<nap_stage || stage>nap_stage+1 {ExitProcess(305);}
                            nap_stage=stage;
                        }else if matches!(pic.anim.kind,LIE|SLEEP) {ExitProcess(306);}
                        let b=pic.body;
                        if !(b.0>=bounds.x as f32 && b.1>=bounds.y as f32 && b.0<bounds.r as f32 && b.1<bounds.b as f32){ExitProcess(71);}
                        if pic.anim.kind>=NAMES.len(){ExitProcess(72);}
                        if let Some((o,t))=pic.toy {
                            found=true;
                            if !(o.0>=bounds.x as f32 && o.1>=bounds.y as f32 && o.0<bounds.r as f32 && o.1<bounds.b as f32 && (t.kind==k || k==FRIEND && t.orange==false && t.size<z)) {ExitProcess(73);}
                        }
                    }
                }
                if k==SLEEP && nap_stage!=3 {ExitProcess(307);}
                if roamer.kind!=0 || found!=matches!(k,BALL|MOUSE|MOTH|DOT|FRIEND) {ExitProcess(74);}
                roamer.begin(k,45,home,z,bounds,true);
                roamer.reset(2435);
                if roamer.at(2440,true).is_some() || roamer.due<4435 || roamer.due>5435 {ExitProcess(75);}
            }
        }
    }
 }
 for k in (18..26).chain(27..=37) {
    for j in 0..120 {
        let mut a=frame(k,j as f32/120.,j%2==0);a.size=1.54;
        p.tile.render(a);let pixels=&*p.tile.raw;
        if !pixels.iter().any(|c|*c>>24==255){ExitProcess(80+k as u32);}
        if pixels.iter().enumerate().any(|(n,c)|*c!=0&&(n%128==0||n%128==127||n<128||n>=127*128)){ExitProcess(120+k as u32);}
    }
 }
 p.input(0x201,P{x:275,y:32},3000);
 if p.tab!=3 {ExitProcess(230);}
 let mut group=0u64;
 for j in 0..108 {
    let old=p.room.recent;
    p.room.surprise(0);
    if old.contains(&p.room.action){ExitProcess(87);}
    group|=1u64<<p.room.action;
    if j%3==0 {p.room.tick(11000,20.,P::default(),true);}
 }
 if group.count_ones()as usize!=NEW_TRICKS{ExitProcess(88);}
 p.room.begin(FRIEND,0);
 p.draw(3300,false,false,false,IDLE);dump(&p,"work/joypair.raw");
 p.room.begin(WATCH,3300);
 p.draw(3430,false,false,false,IDLE);dump(&p,"work/room.raw");
 for i in 0..5{
    p.input(0x201,P{x:75+i*144,y:490},4000);
    if selected()!=i as usize {ExitProcess(231);}
    for k in [IDLE,WALK,RUN,PET,FEED,BOX,WATCH,SIT,LEFT,RIGHT,BOTH,DRAG,HUG,KNEAD,WAVE,BUBBLES,DREAM,DAISY]{
      for j in 0..24{
         let mut a=frame(k,j as f32/24.,j%2==1);a.size=1.54;
         p.tile.render(a);
         if (&*p.tile.raw).iter().enumerate().any(|(n,c)|*c!=0&&(n%128==0||n%128==127||n<128||n>=127*128)){ExitProcess(240+k as u32);}
      }
    }
 }
 for i in 0..4 {
    p.input(0x201,P{x:80+180*i,y:391},5000);
    if p.room.action!=TOOLS[i as usize]{ExitProcess(232);}
    p.draw(6150,false,false,false,IDLE);
    if i==0 {dump(&p,"work/pet.raw");}
    if i==1 {dump(&p,"work/fish.raw");}
    if i==2 {dump(&p,"work/box.raw");}
 }
 p.input(0x201,P{x:525,y:230},6200);
 for j in 0..26{p.input(0x200,P{x:612,y:240},6220+j*28);p.draw(6220+j*28,true,false,false,IDLE);}
 if !p.room.chase || length(p.room.pos,(612.,240.))>59. {ExitProcess(233);}
 dump(&p,"work/laser.raw");
 p.input(0x202,P{x:612,y:240},7080);
 if p.room.chase||p.room.action!=PET {ExitProcess(234);}
 let mut fast=Motion::new();
 let mut peak=0f32;
 let mut faded=false;
 let mut dizzy_seen=false;
 for j in 1..350 {
    let a=fast.tick(j*8,8,0,0,if j<90 && j%4==1 {120}else{0},0,0,false,false,false,false);
    if j==1 && !(a.charge.strength>0. && a.charge.strength<0.3){ExitProcess(270);}
    peak=peak.max(a.charge.strength);
    faded|=a.charge.fade>0. && a.charge.fade<0.5;
    if a.kind==DIZZY {dizzy_seen=true;if a.charge.fade!=0.{ExitProcess(271);}}
 }
 if peak<0.99 || !dizzy_seen || !faded{ExitProcess(272);}
 let reference=Surface::new(128,128);
 for k in [TWIRL,ROLL,OIIA] {
  for z in [0.86,1.21,1.54,1.61]{
   for dir in [-1.,1.] {
    for j in 0..32 {
       let mut a=frame(k,j as f32/32.,j%2==1);a.size=z;
       a.charge.spin(7.,j*33,6.,dir,1.3);
       a.charge.angle=dir*a.progress*TAU;
       p.tile.render(a);
       let pixels=&*p.tile.raw;
       let mut count=0;
       for (i,c) in pixels.iter().enumerate() {
           let alpha=c>>24;
           if *c!=0&&(i%128==0||i%128==127||i<128||i>=127*128){ExitProcess(273);}
           if (c&255)>alpha||((c>>8)&255)>alpha||((c>>16)&255)>alpha {ExitProcess(274);}
           if (c&255)>140 && ((c>>16)&255)<90 {count+=1;}
       }
       let mut unlit=a;unlit.charge=Charge::default();
       reference.render(unlit);
       let same=pixels.iter().zip((&*reference.raw).iter()).all(|(lit,plain)|lit==plain);
       if k==ROLL {if count<28 || same{ExitProcess(275);}}
       else if !same {ExitProcess(277);}
    }
   }
  }
 }
 reference.free();
 let mut guarded=frame(ROLL,0.26,false);
 guarded.charge.spin(6.,40,4.,-1.,2.);guarded.aim=Some((23.,-2.));
 p.tile.render(guarded);
 let mut other=guarded;other.charge.fade=0.;
 let test=Surface::new(128,128);test.render(other);
 if (&*p.tile.raw).iter().zip((&*test.raw).iter()).any(|(a,b)|a!=b){ExitProcess(276);}
 test.free();
 let mut frequency=0;QueryPerformanceFrequency(&mut frequency);
 let mut times=[0u64;2];
 for mode in 0..2{
   let start=stamp();
   for i in 0..900{
      let mut a=frame(ROLL,(i%56)as f32/56.,false);
      a.size=1.54;
      if mode==1 {a.charge.spin(6.,i as u64*6,7.,1.,1.);a.charge.angle=TAU*a.progress;}
      p.tile.render(a);
   }
   times[mode]=(stamp()-start)*1000000/frequency;
 }
 let file=CreateFileW(wide::<100>("work/lively_perf.dat").as_ptr(),0x40000000,0,0,2,0x80,0);
 let mut written=0;WriteFile(file,times.as_ptr() as *const u8,16,&mut written,0);CloseHandle(file);
 p.close();
 if CoInitializeEx(0,0)>=0 {
    let v=endpoint();let level=read_volume(v);drop_com(v);
    // Hosted Windows runners may have no audio output device.
    if v!=0 && !(0..=100).contains(&level) {ExitProcess(40);}
 }
 ExitProcess(0)
}
