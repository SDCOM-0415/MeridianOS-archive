#!/bin/bash
set -euo pipefail
for tool in gcc g++ clang clang++ ld.lld rustc; do "$tool" --version | head -1; done
make -j2 sdk-dist sdk-lines sdk-sysroot native-mrdargs native-mrdargs-ipc native-mrdsh native-mrdsh-command native-mrdsh-ipc native-init native-storage-services native-logind
sha256sum build/native-{mrdargs{,-ipc}/mrdargs,mrdsh{,-ipc,-command}/mrdsh,init/init,mountd/mountd,deviced/deviced,logind/logind}
wc -c build/native-mrdargs*/mrdargs
