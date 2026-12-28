#!/bin/bash
# Rust's safe API must not let a caller edit borrowed startup bytes.
set -euo pipefail
export MERIDIAN_SDK_DIR="$PWD/build/sdk-dist"
d=$(mktemp -d)
for mode in after_use cursor field environment header; do
    cat > "$d/client.rs" <<'RS'
#![no_std]
pub mod native_v1 {
    include!(concat!(env!("MERIDIAN_SDK_DIR"), "/share/meridian/rust/native_v1.rs"));
}
pub mod start_data_v1 {
    include!(concat!(env!("MERIDIAN_SDK_DIR"), "/share/meridian/rust/start_data_v1.rs"));
}
pub mod native_args_v1 {
    include!(concat!(env!("MERIDIAN_SDK_DIR"), "/share/meridian/rust/native_args_v1.rs"));
}
pub fn sample(bytes: &mut [u8]) -> Option<usize> {
    let mut args = native_args_v1::Arguments::open(bytes)?;
RS
    case "$mode" in
        after_use) body='let n = args.next()?.len(); bytes[0] = 0; Some(n)' ;;
        cursor) body='bytes[0] = 0; Some(args.next()?.len())' ;;
        field) body='let field = args.next()?; bytes[0] = 0; Some(field.len())' ;;
        environment) body='let v = args.environment(b"A").ok()?; bytes[0] = 0; Some(v.len())' ;;
        header) body='let h = args.entry(); bytes[0] = 0; Some(h.bytes as usize)' ;;
    esac
    printf '    %s\n}\n' "$body" >> "$d/client.rs"
    if rustc --edition=2021 --crate-type=lib --emit=metadata -A unused_mut "$d/client.rs" \
        -o "$d/client.rmeta" 2>"$d/error"; then
        test "$mode" = after_use
        echo 'PASS releasing borrow after last use'
    else
        test "$mode" != after_use
        grep -q 'error\[E0506\]' "$d/error" || { cat "$d/error"; exit 1; }
        echo "PASS $mode: E0506 while borrowed"
    fi
done
