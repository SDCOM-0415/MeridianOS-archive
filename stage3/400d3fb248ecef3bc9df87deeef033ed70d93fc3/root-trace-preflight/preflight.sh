set -eux
src=$1
tool=$src/build/installed-root/mrd-installed-programs
mkdir -p root/bin root/sbin root/etc/meridian root/usr/share/meridian
find root -type d -exec chmod 0755 {} +
cp "$src/build/installed-root/kernel.base" "$src/build/early.img" .
install -m 0555 "$src/build/native-mrdsh/mrdsh" root/bin/mrdsh
for p in deviced init logind mountd; do install -m 0555 "$src/build/native-$p/$p" "root/sbin/$p"; done
install -m 0644 "$src/src/resources/defaults.conf" root/etc/meridian/defaults.conf
install -m 0444 "$src/LICENSE" root/usr/share/meridian/LICENSE
install -m 0444 "$src/build/live-resources/MERIDIAN.RSC" root/usr/share/meridian/MERIDIAN.RSC
row() { hash=$(sha256sum < "$2"); printf '%s %s %s\n' "$1" "$(stat -c %s -- "$2")" "${hash%% *}"; }
{ printf 'MRDSYS 1 dev\n'; row kernel kernel.base; row early early.img; row shell root/bin/mrdsh; row defaults root/etc/meridian/defaults.conf; row device root/sbin/deviced; row init root/sbin/init; row login root/sbin/logind; row mount root/sbin/mountd; row license root/usr/share/meridian/LICENSE; row tty root/usr/share/meridian/MERIDIAN.RSC; } >qa.system.plan
"$tool" manifest <qa.system.plan
test "$(stat -c %s system.manifest)" = 1680
install -m 0444 system.manifest root/usr/share/meridian/system.manifest
printf 'FILES %s\n' "$(find root -type f | wc -l)"
test ! -e ROOT.IMG
