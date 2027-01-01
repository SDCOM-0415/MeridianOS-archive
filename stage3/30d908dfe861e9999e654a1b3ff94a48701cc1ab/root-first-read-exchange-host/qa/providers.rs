
// Parallel, non-deployable test providers. No logind binding can succeed.
#[cfg(all(test,qa_exchange,target_os="linux",target_arch="x86_64"))]
mod exchange_providers {
    use super::*;
    extern "C" {fn qa_permission()->bool;}
    unsafe extern "C" fn hold(p:*const Identity,root:u64,home:u64,a:u64,b:u64,c:u64)->u64 {
        assert!((*p).uid==996 && root==3 && matches!(home,0|4) && 0<a && a<b && b<c);
        71
    }
    unsafe extern "C" fn claim(s:*const Scope)->u64 {
        let a=&*s;assert!(a.init.uid==996 && a.root==3 && a.terminal==71 && a.input<a.output && a.output<a.error);72
    }
    unsafe extern "C" fn tty(p:*const Identity,h:u64,w:*const Identity)->bool {
        h==71 && (*p).uid==996 && w.is_null()
    }
    unsafe extern "C" fn source(p:*const Scope,h:u64,w:*const Identity)->bool {
        h==72 && (*p).init.uid==996 && (*p).terminal==71 && w.is_null() && qa_permission()
    }
    unsafe extern "C" fn no_bind<T>(_:*const T,_:u64,_:*const Identity)->bool {false}
    unsafe extern "C" fn no_detach<T>(_:*const T,_:u64,_:*const Identity){panic!("no login binding")}
    unsafe extern "C" fn retire<T>(_:*const T,_:u64){}
    #[no_mangle] unsafe extern "C" fn qa_providers(){
        assert!(os_process_boot_terminal_v1(Terminal{version:1,size:48,hold:Some(hold),hooks:Hooks{
            bind:Some(no_bind),current:Some(tty),detach:Some(no_detach),release:Some(retire)}}));
        assert!(os_process_boot_credentials_v1(Credentials{version:1,size:48,reserve:Some(claim),hooks:Hooks{
            bind:Some(no_bind),current:Some(source),detach:Some(no_detach),release:Some(retire)}}));
        assert!(os_process_boot_authority_v1());
    }
}
