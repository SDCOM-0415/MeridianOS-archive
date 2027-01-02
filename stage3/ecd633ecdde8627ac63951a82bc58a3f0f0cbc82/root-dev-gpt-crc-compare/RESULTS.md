# 真实根卷首读：GPT CRC 查表与逐位对照

北京时间 2027-01-03，开发档基线 `ecd633ecdde8627ac63951a82bc58a3f0f0cbc82`（main 此时的独立 HOME 启动变更不参与本实验），QEMU 10.0.13、q35 TCG、1 vCPU、256 MiB、无网卡、无键盘输入。按固件分三对，先后顺序 AB、BA、AB，独占顺序冷启动。布局 A，均从实际 ext4 根卷首读启动服务。A 保留正式的 IEEE CRC-32 查表；B 仅在本地对照用既有逐位 `advance_byte` 计算同一个 CRC（[补丁](bit.patch) SHA-256 `e3efe8fd2c3cd8c232f82535772a6709c254aad7b099ce5b69a65424f7d9ad96`）。未更改多块策略、GPT 主备内容比较、读盘、启动准入或截止，B 不进入 main。

| 配对 | A 查表：四段 / 合计 tick | B 逐位：四段 / 合计 tick | B-A | A / B 整窗盘读 |
|---|---|---|---:|---:|
| SeaBIOS 1 | 0,28,1,2 / 31 | 0,8,0,1 / 9 | -22 | 9609 / 9608 |
| SeaBIOS 2 | 1,7,0,1 / 9 | 1,8,0,1 / 10 | +1 | 9734 / 9608 |
| SeaBIOS 3 | 1,16,1,1 / 19 | 1,13,0,1 / 15 | -4 | 9859 / 9733 |
| OVMF 1 | 0,8,0,1 / 9 | 1,8,1,0 / 10 | +1 | 8130 / 8130 |
| OVMF 2 | 1,16,1,0 / 18 | 0,10,0,1 / 11 | -7 | 8380 / 8380 |
| OVMF 3 | 1,10,0,1 / 12 | 1,9,0,1 / 11 | -1 | 8255 / 8380 |

12/12 实际首读、三个服务就绪并到受保护登录提示（[SeaBIOS A](bios-table-login.png)、[OVMF B](ovmf-bit-login.png)）。同一个固件内画面一致。两档均 0 盘写操作／字节；SeaBIOS 各窗口 0 flush，OVMF 各窗口 6 flush，不逐次归因。基线 9–31 tick，逐位 9–15 tick，配对差从 -22 至 +1；跨两固件没有稳定变慢的方向，试验不能把旧首读超时单独归因给逐位 CRC，也不能证明查表有害。测到的是整条来宾实际首读，不是 CRC 微基准；整窗盘读量也不等于该阶段盘读量。两档都没有复现旧超时，保持 main 原优化。正式登录、会话、独立 HOME 及冷重启写回均不是本次范围。

用前期[就绪细分批次](../root-dev-init-ready-detail/RESULTS.md)完全相同的构建开关生成两档；原 early.img、五 ELF、TTY 资源均逐项摘要相同。A kernel.base 774144 B，810bf09e92f811e9cced32864212b9acdbf2cfa641f2ed294df6a96340d69312；B 773632 B，fae21cd0e9e722f090e0559d05aec237daed0b60f0fa010a2e316241f21c2eda。用原版 mrd-installed-programs 对两边分别核定 manifest、pack、seal、独立 verify-system；原版 GPT/ESP/Legacy 读回、ROOT 空槽和 e2fsck -fn 通过。ROOT 原始分区只差第 302 个页（MRDSYS 内的内核构建摘要/长度）。A、B 专用只读盘在各自每次重启前后 SHA 一致，分别为 c6e8b9b24b83087d10c28c47a3cf42ac7b1fed67a76e25cd4ea7a9c74145af2c 与 44cc62b7356b8938c3c3c04861ab8d7558d9e2072dbad5b47703b0053e1ff38b。仍沿用原只读 `run.py` 和新的一次性批准；未归档盘、启动批准、二进制或实际凭据。编译对照完成后还原本地源，不留分支。

关键来宾段：

```text
INSTALLED: VFS unique / published; read-only ext4
INSTALLED: init and three services signalled ready; no login implied
INSTALLED DEV QA: first READ timing 0 28 1 2   [SeaBIOS A1]
INSTALLED DEV QA: first READ timing 0 8 0 1    [SeaBIOS B1]
```

## 完整日志和归档截图 SHA-256

```text
302501260974212f53ad2dcf9514ab2ee07942fd53af33e2f6b1146eb0718e3e  base/bios-1/serial.log
017b0bc867f9237e82d048c60015c6f88acbda8aae5e9e3c08a55fb573eb6214  base/bios-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/bios-1/stderr.log
247c5a27c6df835289f463d9c70d143d88fede33c6830ba6649e207420054d81  base/bios-2/serial.log
fd33ec3290acbe0793724a78995596388c54e2603402e0e39e11ae1cc0de2dc3  base/bios-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/bios-2/stderr.log
4f00d8b7128f34e2754879a5fcdb949cac19ad49ecc626938a2b79b39335dd0b  base/bios-3/serial.log
567b59302ebb3525b1369970253565c5aba7bac853e537c08ac6d4738d26a0ce  base/bios-3/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/bios-3/stderr.log
78799b11afad02dbc71c6961b3c5e2e84351c578d9991c8d09b2471e6dfe80ae  base/uefi-1/serial.log
16f16fe0fd4be97e221d42f3ff96af16451140b610a9a8fdf892c1dcc01189b2  base/uefi-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/uefi-1/stderr.log
083d3c13b35bed62fe91b17e33b521f8ab9b16ee39cade3ba3f862a084f27db5  base/uefi-2/serial.log
77183f2d348738ddbb0d1b046a67888c345ee01f4c92c42725c3fdd67e6f38b9  base/uefi-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/uefi-2/stderr.log
778772ef716de156ae8a03b05aa7a859a6b181e0e3e063ffde7e809de2771706  base/uefi-3/serial.log
1c1af15fa80c7e674574f55390bb43dd689f12e959e705424f52fa25c0053e94  base/uefi-3/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/uefi-3/stderr.log
eab2e1461a3cc93560a1e66987ad41c7e52051aa5e44f0f384394f37dd53ed43  bit/bios-1/serial.log
829f237ef688113d7c25217ecae37974c6beb3e9aead85f3c74b31c7a7563931  bit/bios-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bit/bios-1/stderr.log
a40a4b83d9778d2e6e5f2f2359518ccd2d04baf05cfcfdf1c9b45c5755c8fcfc  bit/bios-2/serial.log
eeabd8e1c741c4ccee7e25b96c782a61b1e2586f67c4552a9d0ec8a5e73aa22d  bit/bios-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bit/bios-2/stderr.log
440582cc1c35e1c2b5403a855225cb22d24dc512a1feb490db6cdb777b1d5179  bit/bios-3/serial.log
992d1e99612c52efa6fb69cbbb1b197b89190fb25be318b9aaa66c2011002f7c  bit/bios-3/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bit/bios-3/stderr.log
39bfbddcedfb888c5bd288fb54684b74396d8f5d4a9005870e27c30a50123101  bit/uefi-1/serial.log
d977eb498d65851f300a1e09cf15760372b49e2d16da63f33e3cdc7bdcd9a8f2  bit/uefi-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bit/uefi-1/stderr.log
f5952692ee9d816bc295a28e63b6b418ac41be5dcc058c0893c05d17cb76d66a  bit/uefi-2/serial.log
c9ff0bad0f4a90a817faf93be1df2b10e2306ba5eeab1bbafafd294082cc36de  bit/uefi-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bit/uefi-2/stderr.log
6432f89bae50e1080cf17ff67f6e60c2151666c3b8cf03349e1e8c481577bf61  bit/uefi-3/serial.log
0a5e1171531eb52a978ab350a6c0909b80516dbc23997d0da685f5ac34d7837b  bit/uefi-3/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bit/uefi-3/stderr.log
d2397fc67c6429fa41a7593bb075efd239958d84a1ba89e6f1fbabecb1dde325  bit-build.log
c1c8b284f36c7c7c9724555e50bb09f29f59b28f0ba90d1a315d66b690f74022  base-preflight.log
8c6e2d7d6dfe59ba987cbaf089229b88c34ea2b5a41010f9cd160d1879f32df7  bit-preflight.log
f745f9dd9214d9a42eb5c7613e1bcacae3dc0d0ce69f410f10ba6dfa36646993  base/bios-1/screen.png
820c4262c683111d4debfb522f48d05bfc63e4d6467c37c97775e6a6efcaba85  bit/uefi-1/screen.png
```
