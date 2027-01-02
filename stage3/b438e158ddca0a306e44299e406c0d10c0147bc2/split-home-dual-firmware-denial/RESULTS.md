# 布局 B 双盘载体与双固件缺保管方拒绝

北京时间 2027-01-03，主仓源码 `b438e158ddca0a306e44299e406c0d10c0147bc2`，未更改主仓源码。Linux 非特权容器、QEMU 10.0.13 q35/TCG、1 vCPU、256 MiB，无网卡、无 KVM、无键盘输入。实验是 **独立双盘介质宿主校验 + 同一拒绝构建的双固件来宾负例**，不是来宾双盘准入正例。

## 载体

- 私有系统盘 128 MiB / 262144×512 B，GPT ESP 2048+126976、ROOT 129024+131072，运行时只读；独立 HOME 66 MiB / 135168×512 B，GPT 2048+131072，LBA 34 全零，运行时具可写能力但本测试不写。两个普通文件、不同 inode 和 GUID，现场使用独占 QEMU 锁。ROOT 无日志、空 /home、/root 0700；HOME 为同一经 e2fsck -fn 校验的合成 ext4，含内部日志与 EXT_ATTR，未装账户。
- `VERSION=dev` 基础链接以原 Makefile 的 `installed-root-programs` 取得同版启动对象。交叉编译已启用双源的 `os_boot_pair_split_identity_v1`、原只读驱动与私有加载器；只用不可构造的 `NoDevice` 和故意无效的 inert plan 让控制器返回 None，编译结果对齐检查后直返 `pair custody unavailable`。它们无法启动真实准入，也**不是部署核准库**。剔除了单盘发布与维护 Shell 对象，保留正常 EFI/Legacy 共同入口。
- PE 202240 B，零导入、基址 0x200000、保留 `os_bios_entry`，D-029 节为 256 B、RVA 0x2f4000。零槽 PE SHA-256 c1d654d87bab7cf80227a38b4fa208a30ce3ee008062340e8bcf03b7461c5582；封存 PE e79ce265c18ff98ff5f348f09e96e2ec22d2ed17b6f5877614c63f863423c189。安装清单 1680 B / 372a9688f54703290170f04c6397dc4532fe0c7658252df89ff49649c5b8e38a；D-029 记录 SHA-256 7f0c021f238ca95cbf1e508ca478f45a3f0ab7f797bbdff10f6cac8ce8786915。原工具执行 manifest、pack、check-system、seal；独立目录执行 verify-system。料盘未归档。
- 原 BIOS 模板和 UEFI carrier 编解码验证公用 PE。宿主以真实 raw 文件、独立固定的 UUID/两份 GPT 与原 Rust 扫描器验证三行匹配，分别加排他文件锁，复核 ROOT_B 原封存及 HOME 身份（非来宾或正式保管方）。实测 GPT 10 次请求、ROOT PREPARE 416 页、CONFIRM 303 页、HOME 身份 2 页；真实保护窗口按三轮盘点另计 33 笔时，同一夹具首窗预计 449/512，**没有用来宾证实窗口预算**。
- 主仓没有额外授权来源。测试脚本 [run-negative.py](run-negative.py) 只允许两个私有夹具路径与预设 SHA，独占无网络启动；[raw-check.rs](raw-check.rs) 是宿主核对，[home-disk.py](home-disk.py) 是可弃数据盘原始格式化封套。预试失败包括无外部 Rust main/panic handler 的错误编译轮廓、误混入维护模块／Shell 符号和一次脚本缓存路径错误。最终仅使用原锁定 BIOS 脚本 SHA-256 99bf82f996c3394a1efa0fef3333a21cb28c0781a139a7201cf55e0c0180976b，不放宽入口权限。

## 来宾负例

| 固件 | 来宾结果 | 系统盘全窗读/写/flush | HOME 全窗读/写/flush |
|---|---|---|---|
| SeaBIOS | D-029 B → 缺保管方 → 停止，不绑定 ROOT | 397 / 0 / 0 | 0 / 0 / 0 |
| OVMF | D-029 B → 缺保管方 → 停止，不绑定 ROOT | 35 / 0 / 6 | 0 / 0 / 0 |

每盘写操作与写字节均为 0，全文 SHA 前后一致。系统盘 3938a753bc783115c4160d14c58c6de63ce0ff55ebecc0c4a95239c8871c5e81、HOME fca94db83290875c6386c7ff0f4ee2df6d5c5d21dbe4c58b8110759f87ce2276。系统盘统计含固件载入；OVMF 的 6 次 flush 不逐次归因、不称为写。证据：[SeaBIOS PNG](bios-stop.png)、[OVMF PNG](uefi-stop.png)。

```text
INSTALLED: record read; HOME B
INSTALLED: pair custody unavailable
INSTALLED: root not bound; stopped
```

这证明真实双固件负向入口可达且拒绝，不证明进入双源协商或正向驱动查盘。没有来宾 ROOT_B 挂载首读、服务启动、登录、会话或 HOME 持久结果，也没有解决历史首读超时。本批没有 ISO、发布、收据、密码、磁盘、二进制或 tarball 入仓。

## 原始日志和截图 SHA-256

```text
1e4d8c7cdccb7ba9a3a050d9033e9c8a905419c5aa35077c44c39f6a0cf67178  bios/serial.log
4f4c87c814585fccc099e289b19564af9932a2f2db9700174b090f444a1f7ea8  bios/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios/stderr.log
a710f60448903dd827dc8c84160c9e980ec4897006535d588178b15049b76202  bios/screen.png
1089b6ac81e4440febd50ae415b529e4aa96680bf053815dc4e14959f31fc22f  uefi/serial.log
fb77f121c0474768bb7bd4e0c2ea57eea5fbdd771d147b1bc6e001f8e86c9de8  uefi/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi/stderr.log
0365779881f82c272d773cec4df4eeb4140619bd164c958c2be2785c761cd28c  uefi/screen.png
b373fb1d9dc60331ecb36a409cd550a571c227f27928df9fd82b56c6baf877a1  base-build.log
fa939d2c166cc84bd399002bf41b6093e2396d1267005ce83dab3a6c436c1d81  negative-objects.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  cross-negative.log
8f50b30c225bd3291a97097b6aa44f4abd4740b764d3ba1decd5d8116a4c30dd  link.log
983c6a980e217dcc80de84c90436f02bca08ddf29c42dd129202121ae516bdda  link-missing-module.log
d2a602ce42dd5bdba027a2138ebb610567a2f323f244e44cc177235deba8cec6  link-maintenance-ref.log
f0f1fc86dcfd0823005d875d8ea9dc4349c365337f29e7d34ba4e04a90bb18f4  link-shell-ref.log
07f28ec3b6ea6f97c84938eca8267b7e0395e3c5e66f953c91fb1a69c17e9688  stage.log
7bb38eb6f8e5485410212305d6b25080bfd0aa86eac2a1c0d62b31968c2bc2a8  root-fsck.log
d38727b7a9045d65146f8bae25da4c47bc45aa6f08ca17b13a2c1384cf487329  carrier-compile.log
ab98dd00cfc1dd6b666425055434469f0f4dd53f07dd6d973e86f43e60e80e16  carrier.log
f6b58c5fcba3a8d86b0cf0545c786e901be2566c66a4340e5c51917c520f4c86  raw-check.log
```
