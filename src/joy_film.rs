#[link(name="kernel32",kind="raw-dylib")]
extern "system" {
 fn CreateFileW(file:*const u16,access:u32,share:u32,attr:H,creation:u32,flags:u32,template:H)->H;
 fn WriteFile(h:H,data:*const u8,n:u32,w:*mut u32,o:H)->i32;
 fn CloseHandle(h:H)->i32;
}
#[no_mangle] pub unsafe extern "system" fn entry()->!{
 SetProcessDPIAware();let inst=GetModuleHandleW(0);register(inst);let p=Panel::new(inst);
 let file=CreateFileW(wide::<100>("work/joy.bgra").as_ptr(),0x40000000,0,0,2,0x80,0);
 let mut game=Play::new(123);
 game.begin(FRIEND,0,(252.,539.),1.62,Rect{x:130,y:464,r:731,b:620},false);
 game.tempo=1000;game.arc=0.23;game.first=(401.,533.);game.second=(625.,532.);
 for i in 0..191u64 {
    let u=i as f32/191.;
    p.rect(0,0,760,620,0,0xfffcf6);
    p.sprite(46,33,61,frame(IDLE,frac(u*2.),false));
    p.label("Misho",82,13,84,37,2,BLACK,false);
    p.label("Tricks",160,14,160,36,2,0x8d5651,false);
    p.rect(586,16,150,32,16,YELLOW);
    p.label("Surprise me",586,16,150,32,1,BLACK,true);
    for (j,k) in [HUG,KNEAD,BUBBLES,DAISY,WAVE,DREAM].iter().copied().enumerate(){
        let x=20+(j%3)as i32*243;
        let y=64+(j/3)as i32*200;
        let q=frac(u*(if k==WAVE{3.}else{2.})+[0.39,0.17,0.18,0.28,0.43,0.34][j]);
        let mut a=frame(k,q,j%2==1);a.dir=1.;
        p.rect(x,y,233,190,21,[0xffe6da,0xeee7fb,0xdaf0f5,0xe2efdc,0xffdee7,0xe6e6fa][j]);
        p.sprite(x+116,y+86,181,a);
        p.label(NAMES[k],x,y+146,233,30,1,BLACK,true);
    }
    p.rect(20,464,719,136,21,0xffedcf);
    p.label("Tiny friend",43,501,138,37,1,BLACK,false);
    p.label("A kitten tags along",43,535,155,24,0,0x745745,false);
    if let Some(scene)=game.at((i*40+5600)%7640,false){
        let at=to_point(scene.body);
        p.sprite(at.x,at.y,150,scene.anim);
        if let Some((loc,kit))=scene.toy{
            let v=to_point(loc);p.sprite(v.x,v.y,(kit.size*93.)as i32,kit);
        }
    }
    GdiFlush();let mut written=0;
    if WriteFile(file,p.back.raw as *const u8,(760*620*4)as u32,&mut written,0)==0||written!=760*620*4{ExitProcess(5);}
 }
 CloseHandle(file);p.close();ExitProcess(0)
}
