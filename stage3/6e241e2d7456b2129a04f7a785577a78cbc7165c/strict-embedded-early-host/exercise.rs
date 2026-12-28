// Use only the actual local build's unsealed template and standalone
// early file. No fabricated package, authorization or execution.
fn main() {
    let mut args = std::env::args().skip(1);
    let source = args.next().unwrap();
    let early_path = args.next().unwrap();
    let early_sum = args.next().unwrap();
    assert!(args.next().is_none());
    let image = fs::read(&source).unwrap();
    let early = fs::read(&early_path).unwrap();
    let sha = hex::<32>(&early_sum, false).unwrap();
    let item = Artifact{bytes:early.len() as u64,sha256:sha};
    assert_eq!(sha256(early.as_slice()).unwrap(), sha);
    let (slot,_,end) = install_pe::locate(&image).unwrap();
    assert_eq!(end, image.len());
    assert_eq!(&image[slot..slot+meridian_installed_root::SIZE], &[0;meridian_installed_root::SIZE]);
    assert_eq!(install_pe::embedded_early(&image), Some(early.as_slice()));
    let mut guard = match original::checksum() {
        Ok(child) => Some(child),
        Err(e) => {
            assert!(e.to_string().contains("expected trusted host tools"));
            None
        },
    };
    if let Some(child) = guard.take() {
        assert!(child.wait_with_output().unwrap().status.success());
        println!("trusted_sha256sum_guard=accepted");
    } else {
        println!("trusted_sha256sum_guard=refused uid={}",fs::symlink_metadata("/usr/bin/sha256sum").unwrap().uid());
    }
    verify_early(&early_path, item, Some(image.clone())).unwrap();
    verify_early(&early_path, item, None).unwrap();
    let other = "ordinary-zero.bin";
    let zero = vec![0;early.len()];
    use std::io::Write;
    fs::File::create_new(other).unwrap().write_all(&zero).unwrap();
    let other_item = Artifact { bytes:zero.len() as u64, sha256:sha256(zero.as_slice()).unwrap() };
    assert_ne!(other_item.sha256,item.sha256);
    // A separately matching file digest does not prove the PE relation.
    verify_early(other,other_item,None).unwrap();
    assert!(verify_early(other,other_item,Some(image.clone())).is_err());
    assert!(verify_early(other,item,Some(image.clone())).is_err());
    assert!(verify_early(&early_path,other_item,Some(image.clone())).is_err());
    assert!(verify_early(&early_path,item,Some(Vec::new())).is_err());
    let mut shortened=0;
    for n in (0..=4096).chain((end-512)..end) {
        assert!(install_pe::embedded_early(&image[..n]).is_none());
        shortened+=1;
    }
    // Inspect only actual section metadata. These dimensions are changed
    // in transient byte slices for rejection tests; no PE is written.
    let u16_at=|i:usize| u16::from_le_bytes(image[i..i+2].try_into().unwrap()) as usize;
    let u32_at=|i:usize| u32::from_le_bytes(image[i..i+4].try_into().unwrap()) as usize;
    let pe = u32_at(60);
    let table = pe+24+u16_at(pe+20);
    let ix=(0..u16_at(pe+6)).map(|n|table+40*n).find(|&i|&image[i..i+8]==b".early\0\0").unwrap();
    let at=u32_at(ix+20);
    let raw=u32_at(ix+16);
    let size=u32_at(ix+8);
    assert!(size>0 && size<raw && raw%512==0 && size<65536);
    assert_eq!(&image[at..at+size],early.as_slice());
    assert_eq!(u32_at(ix+36),0x4000_0040);
    assert_ne!(u32_at(ix+12),at);
    for (off,value) in [(36,0_u32),(36,0x4000_0000),(8,0),(8,raw as u32+1),(8,65537),(16,0),(20,0)] {
        let mut scratch=image.clone();
        scratch[ix+off..ix+off+4].copy_from_slice(&value.to_le_bytes());
        assert!(install_pe::embedded_early(&scratch).is_none());
    }
    // A logical length smaller than the independent input must reject.
    let mut shorter=image.clone();
    shorter[ix+8..ix+12].copy_from_slice(&(size as u32-1).to_le_bytes());
    assert!(install_pe::locate(&shorter).is_some());
    assert!(verify_early(&early_path,item,Some(shorter)).is_err());
    // Padding is not part of .early. This test changes only an in-memory
    // spare byte. Full PE integrity still belongs to verify_sealed.
    let mut pad=image.clone(); pad[at+size]^=1;
    assert_eq!(install_pe::embedded_early(&pad),Some(early.as_slice()));
    let mut other_handle=File::open(other).unwrap();
    assert!(check_end(other,&mut other_handle,other_item.bytes).is_err());
    let mut tail=Vec::new();
    other_handle.read_to_end(&mut tail).unwrap();
    assert!(check_end(&early_path,&mut other_handle,item.bytes).is_err());
    assert!(check_end(other,&mut other_handle,item.bytes-1).is_err());
    check_end(other,&mut other_handle,item.bytes).unwrap();
    assert_eq!(fs::read(&source).unwrap(),image);
    assert_eq!(fs::read(&early_path).unwrap(),early);
    println!("unsealed={} early={} raw={} pe_offset={} slot={} truncations={} shape_reject=7 length_reject=1 data_or_digest_reject=4 eof_reject=3 matching=1 no_binding_controls=2 padding_excluded=1 unchanged=2",image.len(),size,raw,at,slot,shortened);
}
