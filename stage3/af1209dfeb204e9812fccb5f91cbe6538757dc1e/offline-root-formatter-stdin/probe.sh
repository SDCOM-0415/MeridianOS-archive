#!/usr/bin/env bash
# Argument is an independently verified Debian e2fsprogs installation prefix.
# Does not operate on any device; it uses private disposable ordinary files.
set -euo pipefail
[[ $1 == /* ]] || exit 2
p=$1
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
export E2FSPROGS_FAKE_TIME=1798050328
export MKE2FS_CONFIG="$p/etc/mke2fs.conf"
lib="$p/usr/lib/x86_64-linux-gnu"
[[ -d $lib ]] && export LD_LIBRARY_PATH="$lib"
mkdir input
printf 'meridian-root-tool-probe\n' >input/marker
truncate -s 16M probe.ext4
tar --format=ustar --owner=0 --group=0 --numeric-owner -cf - -C input marker | "$p/usr/sbin/mke2fs" -q -t ext4 -F -d - probe.ext4
"$p/usr/sbin/debugfs" -R 'cat /marker' probe.ext4 >readback
cmp input/marker readback
"$p/usr/sbin/e2fsck" -fn probe.ext4
printf 'Recovered marker SHA256: '; sha256sum readback
printf 'Disposable ordinary probe: PASS\n'
