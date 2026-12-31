//! Read only unsealed, local build products. Do not construct any approval.
#![forbid(unsafe_code)]
mod install_pe;
use std::fs;
fn main() {
    let image = fs::read("build/installed-root/kernel.base").unwrap();
    let (at, _, end) = install_pe::locate(&image).expect("invalid deployment PE");
    assert_eq!(end, image.len(), "unexpected overlay");
    assert_eq!(image.len() % 512, 0);
    assert!(image.len() <= 1_031_680);
    assert_eq!(image[at..at+512], [0u8;512]);
    let early = fs::read("build/early.img").unwrap();
    assert_eq!(install_pe::embedded_early(&image), Some(early.as_slice()));
    println!("PE: slot 256 B (+padding) empty; early matches; layout & size checked");
    let mut programs: Vec<Vec<u8>> = Vec::new();
    for p in ["init","deviced","logind","mrdsh","mountd"] {
        let elf = fs::read(format!("build/native-{p}/{p}")).unwrap();
        assert!(meridian_elf::deployment_program(&elf));
        assert!(!programs.contains(&elf));
        programs.push(elf);
    }
    println!("Distinct native x86_64 ELF inputs parsed: {}", programs.len());
}
