# 根卷首读：失败排空后的最终交换答复取证

- 2027-01-02（UTC+8）；基线 `0025c882271fb572fd359b3c1e9b7ad638a290ca`，候选主仓提交 `e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de`、树 `dcb5a32ada19ba4267ce6b1cf25034cf7bb53d4c`。Linux x86-64 云容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2。无 QEMU 或物理磁盘，无截图。不打 tag、不发 Release、不生成 ISO。不是修复历史挂载超时。
- 关闭挂载观测时，候选与基线部署 `process.obj` 逐字节一致，SHA-256 `3967f65b4bc8a0bda3b5c1eaf94bab6b86f9668374b0678a7b91b3e701380e1a`。显式首读档与周期档各完成未封装模板构建，分别 661504/662016 字节。普通 `make all check` 通过，含 23 项 Python 单测及宿主 C 测试；Python 测试的 QEMU 行为为测试替身，并未启动来宾。
- 生产逻辑不改截止、授权、I/O、READY 字节、派发、返回、重试；仅在已通过最终 VFS 归还检查且成功唤醒并取到匹配答复时记位，在现有失败排空尾声输出。位 1：首条 184 B READ 最终答复；位 2：mountd 拿到发送成功答复；位 4：init 拿到接收成功答复。后两位独立，不按谁先被调度推断提交顺序；缺位/缺行未知。既有失败八字段及分桶不改。观测不声称进入用户态或已登录。
- 双固件真实首读、服务启动和登录仍未验；当前部署入口没有正式接入受信认证后端。不能把补齐证据视为历史根因定位或修复。

## 验证

1. 正常观测与周期观测、O0/O2 四档，直接执行原 Rust 观测器加候选回复钩子，共 40/40。验证无首读不会凭 SEND/RECV 形成记录，BIND/失败不误记，发送/接收可反序或重复且结果不变，失败输出只消费一次；移除候选新增行后输出逐字节等于基线。最初单元夹具误用非 Copy 的枚举数组索引，编译报 E0508；改成匹配分支后通过，未改被测枚举。
2. [原 Exchange 宿主夹具](https://github.com/SDCOM-0415/MeridianOS-archive/blob/f75ade703340e8e057ffe7377e8f24363e9c679a/stage3/30d908dfe861e9999e654a1b3ff94a48701cc1ab/root-first-read-exchange-host/RESULTS.md)，Clang/GCC 各 O0/O2，四档各 58/58 共 232/232。实际走候选 D-028 分派、Exchange、VFS 借还适配、Registry、FIFO 和 C 挂载入口。只模拟 HAL、时钟、任务、介质和上游授权；不会发布来宾或绕过部署。两个布局均验证：正常首读+收件为 7；首读成功后 SEND 超时为 1；SEND 成功而 init 超时/取消为 3；首读复制后 VFS 归还失败仍未标记成功。直接模拟的调用若缺少正常 BIND→TICKS，不补记首读。起初集成夹具把日志函数追加在测试模块外，编译报缺 `std`/`c_char`；移入模块后通过。
3. 取证前后没有修改 `docs/roadmap.md`。证据仅说明失败日志能区分内核边界，不说明哪段真实启动慢，也没有缩短任何一次 READ。

关键摘录（Clang O2，A）：

```text
case 0:  mount replies 7   (read/send/receive all 0)
case 8:  mount replies 1   (first read 0; send 11)
case 17: mount replies 3   (first read/send 0; receive 11, ready bit remains zero)
case 27: mount replies 3   (first read/send 0; receive cancelled)
TOTAL=58 FAILED=0
```

## 复现

将主仓干净基线 `0025c88` 检出至 `repo/`，保持 HEAD 不变，在该目录以 `git apply ../qa/candidate.patch` 得到候选源码。将本目录脚本放于夹具根的 `qa/`。从上文固定存档 commit 取 Exchange 的六个原始 QA 文件（build.sh、exchange.rs、module.c、providers.rs、reader.rs、run.sh）放于 `xqa/`；单元比较直接从基线 HEAD 提取原 Rust 观测模块，集成脚本只修改夹具并从候选工作树复制两个被测模块。

```sh
# 已有仓库约定的 Rust/LLVM 工具。分别构建 native 后切回 UEFI sysroot。
bash qa/test.sh
python3 qa/integrate.py
for cc in clang gcc; do
  for opt in 0 2; do
    bash xqa/build.sh repo "x-$cc-$opt" "$cc" "$opt"
    bash xqa/run.sh "x-$cc-$opt" > "x-$cc-$opt.log"
  done
done
python3 qa/check-integrated.py x-clang-0.log x-clang-2.log x-gcc-0.log x-gcc-2.log
```

普通档：`make VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 -j4 all check`。观测档在相同版本参数加 `PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE=1`，运行 `installed-root-programs`，周期增加 `INSTALLED_MOUNT_PERIODIC_TRACE=1`。关闭版比较相同 flags、`INSTALLED_MOUNT_TRACE=0` 下的 `build/installed-root/boot/process.obj`。

## 完整日志 SHA-256

```text
d8cb7a1d313cdcda76131b081daecf2e0c8de39b0f5d70d2c00e7f007f1a9fa5  all-check.log
245418cebbec455f807f9f7a972398c3357256da9c6dff0a2c23fc1b0affd65d  base-off.log
2656dc532fbe95693db9dbe0f4ad45c8a7a2457ceec739793e83358e13b3533c  build.log
b29f64de66afabf7d6a1d8ef44fe64c0e8a266ac99214e88be2b9418f1163182  candidate-config.log
3914d35f6be28b6d1e6a5eafa82af8fd6220b24a1a220cab8fd557c99d8c84f5  first-0.log
3914d35f6be28b6d1e6a5eafa82af8fd6220b24a1a220cab8fd557c99d8c84f5  first-2.log
fd2019c4c012f32e716e9633c5c8744721a1d94beccd84d896b2c5a2f1ad1196  native.log
3914d35f6be28b6d1e6a5eafa82af8fd6220b24a1a220cab8fd557c99d8c84f5  periodic-0.log
3914d35f6be28b6d1e6a5eafa82af8fd6220b24a1a220cab8fd557c99d8c84f5  periodic-2.log
1f43c1ec1dea7423514df088e5daa8e1b9876491e69fff6e3b2d0a05bea6b86f  x-check.log
caefab45d81304388e17b76b4143c7ba01b8ac7afe6d1b20d5180bce5811f2e9  x-cla2-build.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  x-cla2-final-build.log
77c439cd55fcfaaf30a769d842b18ef7fac151e075f28758b13886e7f864b709  x-cla2-final.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  x-clang-0-build.log
0d2ef8765e36414322006b98ffe0dd9a504f883903c7cdbd1aa3789c4627f678  x-clang-0.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  x-gcc-0-build.log
9b7e6274eab8950f61098f733b664b1b1bf312ff6e469485c3739a50ab301bac  x-gcc-0.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  x-gcc-2-build.log
77c439cd55fcfaaf30a769d842b18ef7fac151e075f28758b13886e7f864b709  x-gcc-2.log
```
