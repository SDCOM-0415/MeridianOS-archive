# 默认 Live 维护 TTY 的 RAMFS 回归：构建与宿主检查

2026-12-28，隔离 Linux x86-64 容器（Debian 13）。主仓 main 干净检出 `f611b49e9642bad2d10e6e3a6cf1b959e45b3b40`，树 `76a85fcafbaa0f650c7d937a8980e0fc54f40fbb`。构建前后均无源码改动。GNU Make 4.4.1、Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GCC 14.2.0、Python 3.13.5、dosfstools 4.2、mtools 4.0.48、xorriso 1.5.6。

```sh
make tools
nice -n 15 make -j3 REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798450626 VERSION=dev all check iso usb
```

两步均返回 0。使用 Makefile 指定的 GitHub raw 完整提交和 11 个 SHA-256，工具校验通过。没有额外功能开关，保留默认模块、容量限制和开发版本。5 项宿主 C 测试、23 项 Python 测试通过，后者的 QMP / 加速器测试使用替身。

```text
Meridian OS tools: tools-20261222-gnu-rm @ f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da
build/test-surface
build/test-boot-map
build/test-tty
build/test-console
build/test-shell
El Torito boot img :   1  BIOS  y   none  0x0000  0x00      4          34
El Torito boot img :   2  UEFI  y   none  0x0000  0x00  32768         541
Ran 23 tests in 0.385s
OK
```

Live PE 为 1,019,392 B（1,991 扇区），比 1,031,680 B 硬上限小 12,288 B。Live 光盘为 20,260,864 B，El Torito BIOS / UEFI 启动项 LBA 分别为 34 和 541。下列为完整日志和成品的 SHA-256；原始日志、镜像、调试符号不入仓。

```text
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  tools.log
7a31aa4cce7605fa1db9ee587cfa0e7a4f3b1ac2c65ac58bcd41067dbafc9aea  build.log
f81b7bdf79b96aabdbd47643ebf1a314253ffd338fea002b08a1c57c36de68da  build/esp/EFI/BOOT/BOOTX64.EFI
c6f3f4b6bf9a5dc9fc8786cbc1113723a2c35a8c84209f19f0269aecb4d396ef  build/kernel.pdb
76f13996e193ff199a6b17a874bfb97af8c33e0cf05a57b69fbdf015fd4ed5ac  build/live/BOOTX64.EFI
cd031ce86288d917ecef5b8bc30002f4ed60c101acfa39edc063209df9ea1062  build/live/kernel.pdb
db84e67ddf6562147aa1980efcd476e1f41822ace39a99eb8f693202a3c31fd7  build/meridian-bios.img
0af388b832520a07afbb4df372eba2868aba5107eef3c2c70b66b1e099d2df89  build/MeridianOS-x86_64.iso
cc7f3928332b20b9508e3b813bfc800914b83c022d7068a5e6d000ca5fb58754  build/MeridianOS-x86_64-usb.img
```

范围只含默认构建和宿主测试。此步骤未启动来宾，也未执行安装、USB 引导、持久写入或普通用户登录；实际双固件维护终端的验收以同批来宾实测为准。不能据此勾选用户态 Shell 或其他阶段条目。
