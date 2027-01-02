use split_storage_frame::{Pair, Side, Projection, Disk, Volume, Handles, Facts, Detail, BIND_BYTES, OBS_BYTES};
#[repr(C)]
#[derive(Clone,Copy)]
struct NativeHandles {reader:u64,error:u64,ready_send:u64,stop_recv:u64}
extern "C" {
    fn mrd_split_binding_v2(b:*const u8,n:usize,role:u16,h:*const NativeHandles)->bool;
    fn mrd_split_matches_v2(b:*const u8,n:usize,o:*const u8,m:usize,role:u16,
                            h:*const NativeHandles,seq:u64,floor:u64,now:u64,end:u64)->bool;
}
const H:NativeHandles=NativeHandles{reader:1,error:7,ready_send:8,stop_recv:9};
fn check(b:&[u8],role:u16,h:&NativeHandles)->bool{unsafe{mrd_split_binding_v2(b.as_ptr(),b.len(),role,h)}}
fn observe(b:&[u8],o:&[u8],role:u16,seq:u64,floor:u64,now:u64,end:u64)->bool{
    unsafe{mrd_split_matches_v2(b.as_ptr(),b.len(),o.as_ptr(),o.len(),role,&H,seq,floor,now,end)}
}
fn input()->Handles{Handles{reader:1,error:7,ready_send:8,stop_recv:9}}
fn pair(role:u16)->Pair{
    let disk=[Disk{route:0x10018,gpt:[0x5b;16],sectors:16_384,epoch:0},
              Disk{route:0x1f820,gpt:[0x69;16],sectors:0x91de4651,epoch:0x87654321}];
    let vol=[Volume{partuuid:[0x02;16],fs_uuid:[0x83;16]}, Volume{partuuid:[0x7c;16],fs_uuid:[0x0c;16]}];
    Pair{view:1,inventory:7,
         sides:[Side{mount:12,incarnation:84,device:0x123443b6_170311a5,queue:0x295a53b6_10234218},
                Side{mount:15,incarnation:73,device:0x128458d6_91b73a92,queue:0x3d1184a5_49b36016}],
         projection:if role==1 {Projection::Mount(vol)} else {Projection::Device(disk)}}
}
fn facts(role:u16)->Facts{
    Facts{read_only:1,durable:2,confirmed:3,distinct_disks:2,detail:if role==1{
        Detail::Mount{root:1,home:2,admin:1,roots:1}
    }else{
        Detail::Device{transport:[1,1],geometry:[1,1],units:[512,512]}
    }}
}
fn matched(b:&[u8],o:&[u8],r:u16)->bool{observe(b,o,r,1,100,100,101)}
fn set64(b:&mut[u8],pos:usize,n:u64){b[pos..pos+8].copy_from_slice(&n.to_le_bytes());}
fn main(){
    let mut cross=0;
    for r in 1..=2 {
        let p=pair(r);
        let b=p.binding(input()).unwrap();
        let o=p.observation(1,100,facts(r)).unwrap();
        assert_eq!(&b[..8],&[2,0,176,0,r as u8,0,2,1]);
        assert_eq!(&o[..8],&[2,0,184,0,r as u8,0,2,2]);
        assert_eq!(&b[8..16],&1u64.to_le_bytes());
        assert_eq!(&b[24..32],&12u64.to_le_bytes());
        assert_eq!(&b[88..96],&15u64.to_le_bytes());
        assert_eq!(&b[168..176],&9u64.to_le_bytes());
        if r==2 { assert_eq!(&b[148..152],&0x87654321u32.to_le_bytes()); }
        assert!(check(&b,r,&H)&&matched(&b,&o,r));
        // Frame can start at a byte boundary that is not naturally aligned.
        let mut unaligned=[0u8;OBS_BYTES+1];unaligned[1..].copy_from_slice(&o);
        assert!(matched(&b,&unaligned[1..],r));

        // Every single-bit change in either wire record breaks this exact
        // expectation, even if the altered frame is otherwise well-formed.
        for byte in 0..BIND_BYTES {
            for bit in 0..8 {
                let mut x=b;
                x[byte]^=1<<bit;
                assert!(!matched(&x,&o,r),"binding {r}/{byte}/{bit}");
                cross+=1;
            }
        }
        for byte in 0..OBS_BYTES {
            for bit in 0..8 {
                let mut x=o;
                x[byte]^=1<<bit;
                assert!(!matched(&b,&x,r),"sample {r}/{byte}/{bit}");
                cross+=1;
            }
        }
        for n in 0..BIND_BYTES {
            assert!(!check(&b[..n],r,&H));
            assert!(!matched(&b[..n],&o,r));
        }
        for n in 0..OBS_BYTES { assert!(!matched(&b,&o[..n],r)); }
        let mut longer=b.to_vec();longer.push(0);
        assert!(!check(&longer,r,&H));
        let mut longer=o.to_vec();longer.push(0);
        assert!(!matched(&b,&longer,r));
        let mut v1=o;v1[0]=1;v1[7]=0;
        assert!(!matched(&b,&v1,r));
        assert!(!matched(&b,&o,3-r));
        assert!(!matched(&b,&o,0));
        assert!(!check(&o[..BIND_BYTES],r,&H));
        assert!(!check(&b,r,&NativeHandles{reader:2,..H}));
        assert!(!check(&b,r,&NativeHandles{error:8,..H}));
        assert!(!check(&b,r,&NativeHandles{ready_send:99,..H}));
        assert!(!check(&b,r,&NativeHandles{stop_recv:0,..H}));
        for (seq,floor,now,end) in [(0,100,100,101),(2,100,100,101),(u64::MAX,100,100,101),
            (1,101,101,102),(1,0,99,102),(1,100,100,100),(1,101,100,102),(1,100,100,u64::MAX)] {
            assert!(!observe(&b,&o,r,seq,floor,now,end));
        }
        assert!(observe(&b,&o,r,1,99,101,102));
        let zero=p.observation(1,0,facts(r)).unwrap();
        assert!(observe(&b,&zero,r,1,0,0,1));
        let last=p.observation(u64::MAX-1,u64::MAX-2,facts(r)).unwrap();
        assert!(observe(&b,&last,r,u64::MAX-1,u64::MAX-2,u64::MAX-2,u64::MAX-1));
        unsafe {
            assert!(!mrd_split_binding_v2(core::ptr::null(),b.len(),r,&H));
            assert!(!mrd_split_binding_v2(b.as_ptr(),b.len(),r,core::ptr::null()));
            assert!(!mrd_split_matches_v2(b.as_ptr(),b.len(),core::ptr::null(),o.len(),r,&H,1,100,100,101));
        }
        // A producer-facing failure must not mint an otherwise valid frame.
        assert!(p.binding(Handles{ready_send:7,..input()}).is_none());
        assert!(p.binding(Handles{reader:11,..input()}).is_none());
        assert!(p.observation(0,100,facts(r)).is_none());
        assert!(p.observation(u64::MAX,100,facts(r)).is_none());
        assert!(p.observation(1,u64::MAX,facts(r)).is_none());
        for bad in [Facts{read_only:3,..facts(r)}, Facts{durable:3,..facts(r)},
                    Facts{confirmed:1,..facts(r)},Facts{distinct_disks:1,..facts(r)},
                    Facts{detail:facts(3-r).detail,..facts(r)}] {
            assert!(p.observation(1,100,bad).is_none());
        }
        let mut q=pair(r);q.sides[1].mount=q.sides[0].mount;
        assert!(q.binding(input()).is_none()); let mut raw=b;set64(&mut raw,88,12);assert!(!check(&raw,r,&H));
        let mut q=pair(r);q.sides[1].queue=q.sides[0].queue;
        assert!(q.binding(input()).is_none()); let mut raw=b;raw.copy_within(48..56,112);assert!(!check(&raw,r,&H));
        let mut q=pair(r);q.sides[1].device=q.sides[0].device;
        assert!(q.binding(input()).is_none()); let mut raw=b;raw.copy_within(40..48,104);assert!(!check(&raw,r,&H));
        let mut q=pair(r);q.sides[1].incarnation=q.sides[0].incarnation;
        assert!(q.binding(input()).is_none()); let mut raw=b;raw.copy_within(32..40,96);assert!(!check(&raw,r,&H));
        match r {
            1=>{
                let mut q=pair(r);
                if let Projection::Mount(v)=&mut q.projection{v[1].fs_uuid=v[0].partuuid;}
                assert!(q.binding(input()).is_none()); let mut raw=b;raw.copy_within(56..72,136);assert!(!check(&raw,r,&H));
                assert!(p.observation(1,100,Facts{detail:Detail::Mount{root:1,home:1,admin:1,roots:1},..facts(r)}).is_none());
            }
            2=>{
                let mut q=pair(r);
                if let Projection::Device(d)=&mut q.projection{d[1].sectors=80;}
                assert!(q.binding(input()).is_none()); let mut raw=b;raw[144..148].copy_from_slice(&80u32.to_le_bytes());assert!(!check(&raw,r,&H));
                if let Projection::Device(d)=&mut q.projection{d[1].sectors=81;}
                let edge=q.binding(input()).unwrap();
                let observed=q.observation(1,100,facts(r)).unwrap();
                assert!(matched(&edge,&observed,r));
                let mut q=pair(r);
                if let Projection::Device(d)=&mut q.projection{d[1].route=d[0].route;}
                assert!(q.binding(input()).is_none()); let mut raw=b;raw.copy_within(56..64,120);assert!(!check(&raw,r,&H));
                assert!(p.observation(1,100,Facts{detail:Detail::Device{transport:[1,1],geometry:[1,1],units:[512,4096]},..facts(r)}).is_none());
            }
            _=>unreachable!()
        }
        println!("role={r}: exact 176/184-byte frames, malformed lengths, phase, clock, geometry, routes and handles checked");
    }
    assert_eq!(cross,5760);
    println!("{cross} cross-language single-bit mismatch rejections passed");
}
