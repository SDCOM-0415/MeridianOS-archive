# 根卷首读：第二次 pending 到期的样本时钟分段
2027-01-01（UTC+8）。主仓 `0025c882271fb572fd359b3c1e9b7ad638a290ca`，源码树 `955705028bd1162867a18e033a256dd461a5b6bc`，基线 `30d908dfe861e9999e654a1b3ff94a48701cc1ab`。Linux x86-64 隔离云机，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0，宿主回放和未封存 COFF/PE 构建。未运行 QEMU、实盘、实际 mountd、登录，无图像、CI、ISO、tag 或 Release。

## 分段的意义
当挂载服务首个 184 B READ 的**第二次 pending 原时钟判定到期**，且该请求成功构造了样本、同一选中票据的两个 pending 时钟夹住样本头原有的 PIT 时钟时，失败记录可新增 `INSTALLED QA: mount sample split`。追加两段原粗桶和 1/2：1=样本头时钟仍早于原截止，2=已到或超过原截止。后者不等于磁盘慢，前者只说明到期发生在样本头时钟之后。样本头在介质、封存块、几何、清单对照之后，仍早于输出构造及后续复核。结果只在排空输出既有失败记录时出现；正常路径不计算这三个字段。没有增加时钟读取、触发 I/O、修改 deadline、ABI 或授权。缺失、逆序、未通过授权、BIND、周期 READ、其他失败不输出。
 
本版常驻授权持续有效、仅 init 和 mountd 已发布、BIND 成功且成功样本抵达第二次 pending 时钟时，源码直达路径在样本头前/后分别执行 8/15 次完整页表核对：每次 `live(0)` 含 7 次，前段额外 1 次写入目标预检，后段额外 1 次工作者映射检查。计数不含外部提供方内部代价和两次 pending 之间窗口外工作；不是来宾性能实测，也不能据此删撤销检查。控制台在这段同步调用内不会插入映像借用，但前段/后段都不是纯 I/O。

## 宿主诊断对照
首读档、首读加周期档各 480 组。分别将基线和新源码按实际观察函数编译，对给定的票据归属、截止端点、样本时钟（含第 0 拍、同拍、逆序、缺样本）、返回结果及 BIND/周期切换各开一进程，比较逐行 stdout。两档均为 `PASS exact_prior_stdout=480 new_line_cases=66 suppressed=414`；移去新行后基线与候选输出逐字段一致。输入时钟由夹具提供，没有执行真实调度或介质。二次排空输出不重复。

```sh
# 单独 QA 目录，从两个固定提交拷贝 installed_mount_trace.rs
# 基线 → baseline.rs；候选 → trace.rs；原样取本目录两个 QA 文件。
for mode in first periodic; do
  extra=(); if [ "$mode" = periodic ]; then extra+=(--cfg os_installed_mount_periodic_trace); fi
  mkdir "$mode"
  rustc --edition=2021 -D warnings -O "${extra[@]}" --cfg prior sample_split_host.rs -o "$mode/baseline"
  rustc --edition=2021 -D warnings -O "${extra[@]}" sample_split_host.rs -o "$mode/candidate"
  python3 sample_split_matrix.py "$mode"
done
```

## 固定 init 首次 READY 接收顺序（独立宿主检查）
以基线原封不动的 `src/user/init/init.c` 和 SDK 编译实际 `mrd_init_v1`。合成 syscall 回调以 100 Hz 逻辑钟与 7 种 SPAWN 延迟组合 8 种首个 RECV/WAIT 结果，验证每次都使用 SPAWN **前**建立的 500 拍原期限。发送仅排队由“不交付，RECV 到期”的回调表示，不是 IPC 实测。仅实际返回正确 READY 且 WAIT 表明 mountd 仍存活的 5 组会尝试启动 deviced（测试立即拒绝，不运行）；另 51 组均不尝试，包括只入队未收件、部分或错报文、取消、早退、到期。不能因此排除正式来宾在首 READ 前排队，或证明 mountd 按时就绪。
 
从主仓根目录运行，`$QA` 指向记录目录：
```sh
for cc in clang gcc; do
  sanitizers=(); if [ "$cc" = gcc ]; then sanitizers+=(-fsanitize=undefined -fno-sanitize-recover=all); fi
  "$cc" -std=c17 -Wall -Wextra -Werror -O2 "${sanitizers[@]}" -Isdk/include -Isrc/user/init "$QA/init_first_ready_host.c" src/user/init/init.c sdk/src/{bytes,start_pack,start_data}.c -o "$QA/$cc"
  "$QA/$cc"
done
```
Clang 与 GCC/UBSan 各 56/56，输出逐字节相同。Clang 初次加 UBSan 因容器缺该工具链的 UBSan 运行库链接失败，改为 Clang 普通、GCC 带 UBSan 后通过。关键段：
```text
PASS cases=56 next_spawn_after_receipt_and_live=5 next_spawn_blocked=51
mode=0 spawn_delay=0 ready_bound=20500 result=8 further_spawn=1 stop=1 reap=1
mode=0 spawn_delay=499 ready_bound=20500 result=8 further_spawn=1 stop=1 reap=1
mode=0 spawn_delay=500 ready_bound=20500 result=9 further_spawn=0 stop=1 reap=1
mode=1 spawn_delay=0 ready_bound=20500 result=9 further_spawn=0 stop=1 reap=1
mode=1 spawn_delay=499 ready_bound=20500 result=9 further_spawn=0 stop=1 reap=1
mode=1 spawn_delay=500 ready_bound=20500 result=9 further_spawn=0 stop=1 reap=1
mode=7 spawn_delay=0 ready_bound=20500 result=10 further_spawn=0 stop=0 reap=0
mode=7 spawn_delay=499 ready_bound=20500 result=10 further_spawn=0 stop=0 reap=0
mode=7 spawn_delay=500 ready_bound=20500 result=9 further_spawn=0 stop=1 reap=1
```

## 未封存构建
`make -j4 VERSION=dev PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE={0或1} INSTALLED_MOUNT_PERIODIC_TRACE={0或1} installed-root-base`。普通禁用、仅首读、追加周期三档通过；以本机 Rust 1.85.1 裸机 sysroot（仅 x86_64-unknown-none 指令）构建用户 ELF，UEFI 目标仍走原 sysroot。初试缺少 `core`（E0463），指定同版裸机 sysroot 后通过。观测关闭的 process.obj 与 reader.rs.obj 分别与原版逐字节相同。首读档 PE 660992 B，SHA-256 `a27c260b6465a9ea7f495c2a4f205ce69dd5a34ec565b57af10bd0e0608d74a5`；周期档 662016 B，`d05319c13558d8b5c4de9701c2bf68ff43f015ad64f1dda5512ff9ea00b886a9`；不封存、不作为获准部署介质。

没有确认历史根因或证明修复。仍需正式准入下在 SeaBIOS、OVMF 各测 init 发布、184 B 首 READ 原期限、监督者实际收件及登录提示，不能用本记录替代。

## 全量日志和夹具 SHA-256
```text
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  clang-build-corrected.log
1748df05833a9b80e3ee877a144b90661133b817a512f39aeff9307fa0bb08fc  clang-build.log
4a6a30c8a59b48a08b1c356234bf4f057bf60df37491c398f9370e3ca55f3585  clang-run.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  gcc-build.log
4a6a30c8a59b48a08b1c356234bf4f057bf60df37491c398f9370e3ca55f3585  gcc-run.log
c310cba5f94f56274c41de62ec5324316b96a99b950a94021fb8e7983bca7015  init_first_ready_host.c
ed4fa24e77a980ac6aaccdb6c244416b4eda7d3e64fd34b43171c2febfaca876  sample_split_host.rs
1a16de3ac6b5e6ad2377afc73b84d5cfbd0b139480557a4a0172b219b79e865e  sample_split_matrix.py
c96f0a3167ed72fe15f86817aa162361f26caac0b92df7c4f240130c07ea7217  first-final-matrix.log
c96f0a3167ed72fe15f86817aa162361f26caac0b92df7c4f240130c07ea7217  periodic-final-matrix.log
70e24ebd122ca26b9ff45a237222164fb6440b0178f1f90a963c3ec0edfd1918  off-build-initial.log
a1a4cc37731819bbf2db370cde24e84686c36023a954f5fa99b44b5a333c03f8  off-build.log
010acb9d62fce995b182b9320aceeace2e7ca1960cbd2c67ca998eb70e51b469  prior-off-build.log
d1de26ee730e009c0c96bc52580cb9662193b45858c5b9366dedfe2f122f11e7  first-final-build.log
1804240fdcc67ec64452b8ea60b2d38de2ae105420e1ffd0baa2eaa11c479370  periodic-final-build.log
```
