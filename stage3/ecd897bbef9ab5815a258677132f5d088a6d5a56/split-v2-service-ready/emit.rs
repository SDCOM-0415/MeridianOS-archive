use split_storage_frame::{Pair, Side, Projection, Disk, Volume, Handles, Facts, Detail};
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

fn main(){
 for role in 1..=2 {
  let p=pair(role);
  std::fs::write(format!("{role}-bind.bin"),p.binding(input()).unwrap()).unwrap();
  std::fs::write(format!("{role}-first.bin"),p.observation(1,103,facts(role)).unwrap()).unwrap();
  std::fs::write(format!("{role}-renew.bin"),p.observation(2,115,facts(role)).unwrap()).unwrap();
 }
}
