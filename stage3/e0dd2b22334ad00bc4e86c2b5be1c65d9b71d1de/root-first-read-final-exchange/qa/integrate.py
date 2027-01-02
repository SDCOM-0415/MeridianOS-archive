from pathlib import Path as P
base=P('xqa/build.sh')
s=base.read_text().replace('30d908dfe861e9999e654a1b3ff94a48701cc1ab','0025c882271fb572fd359b3c1e9b7ad638a290ca')
s=s.replace('test -z "$(git -C "$src" status --porcelain --untracked-files=no)"','git -C "$src" diff --check')
s=s.replace('cd "$QA_TREE"','''for f in installed_child_io.rs installed_mount_trace.rs; do
    cp "$src/src/kernel/$f" "$QA_TREE/src/kernel/$f"
done
cd "$QA_TREE"''')
s=s.replace('flags=(--cfg qa_exchange','flags=(--cfg os_installed_mount_trace --cfg qa_exchange')
base.write_text(s)
p=P('xqa/exchange.rs')
s=p.read_text()
st='    let caller=actor(t);\n    let cancel='
assert s.count(st)==1
s=s.replace(st,'    trace::os_installed_mount_park_v1(sim(|x|x.now),true);\n'+st)
st='    let registry=unsafe{qa_registry()};'
assert s.count(st)==1
s=s.replace(st,'    trace::os_installed_mount_failure_v1();\n'+st)
b=s.rstrip().rindex("}")
s=s[:b]+'''
#[no_mangle] extern "C" fn os_log(s:*const c_char){
    std::print!("{}",unsafe{std::ffi::CStr::from_ptr(s)}.to_str().unwrap());
}
#[no_mangle] extern "C" fn os_log_uint(n:u64){std::print!("{n}");}
#[no_mangle] extern "C" fn os_log_char(c:c_char){std::print!("{}",c as u8 as char);}
#[no_mangle] extern "C" fn os_installed_mount_window_v1(_:bool)->u8{0}
'''+'}\n'
p.write_text(s)
