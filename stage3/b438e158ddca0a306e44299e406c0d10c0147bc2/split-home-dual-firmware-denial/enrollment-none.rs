#![no_std]
use meridian_provider::home_pair_watch::entry::{Site, Fence, Drive, Mount, Partition, Scope, split::admission::Plan};
const PART: Partition = Partition {id:[0;16],slot:0,first:0,blocks:0};
const MOUNT: Mount = Mount {partition:PART,fs_uuid:[0;16],mount:0};
const DRIVE: Drive = Drive {route:0,identity:0,io_generation:0,epoch:0,disk:[0;16],sectors:0,sector_bytes:0,read_only:true,durable_flush:false};
// Deliberately invalid fixture. It can exercise the missing controller
// branch but cannot be admitted even if a controller were later added.
static INERT: Plan=Plan::new(Site{record:[0;256],fence:Fence{
    approval:0,view:0,inventory:0,root:MOUNT,home:None,esp:None,system:DRIVE,data:DRIVE,lease:0,scope:Scope::ReadOnly,
}});
pub fn plan_v1() -> Option<&'static Plan> {Some(&INERT)}
pub fn site_v1() -> Option<&'static Site> {None}
