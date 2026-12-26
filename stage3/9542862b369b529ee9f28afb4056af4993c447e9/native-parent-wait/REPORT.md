# 原生父子进程 SPAWN / WAIT：宿主及构建记录

2026-12-26，主仓提交 `9542862b369b529ee9f28afb4056af4993c447e9`。下列为**受控内建父子程序**的专项，普通父进程自行发起 SPAWN、WAIT，监督者正常情况下只收父进程。不是可加载任意 ELF 的通用启动器，不含用户 IPC 收发、根卷、登录或 Shell。这里的宿主结果不是 CPL3 运行证据，真实来宾与截图另记。

## 交付树：按最新主仓重基

自 GitHub 浅检出 `93a6ad70c7aa9c0e774bafece0750f08646b8216`，核对树为 `068a680bd0af10762bcaff54878e51b651e35385`。分别应用下述最小抽取与 WAIT 补丁，无冲突、未改动补丁。两步树依次是 `733bbf7b9212a54468d237a398a1000e8db8844c` 和 **`86a47ddd3cfadbec5df591968d042f2eff797176`**。与上次树相比，本批次 13 个文件里只有 BUILD.md 的无关上游段落不同，其余 12 个文件全部相同。再验 24 条链接、14 个锚点和路线图复选框一致性通过。

对新树独立执行下方同一条干净构建命令，23 个 Python 单测通过，`all check iso usb` 均成功，ESP/Live 仍为 479,232/1,024,000 B。用相同夹具对新树复跑四组宿主测试，所有计数与原树一致。以下是新树实际产物的 SHA-256：

```text
f82cde561d21f87790be327566add2c9ca4c3b7afa811cd821f4de1b7c905a98  build/esp/EFI/BOOT/BOOTX64.EFI
58b12c6afdf3ad8a2f25aa3e76738f192929f0fb3c7a9f3705e7e27751c53645  build/live/BOOTX64.EFI
39fd8b8b06bc0ac93baffe04b100ae9e6163a537d53537d8dd94c9667bcd6285  build/MeridianOS-x86_64.iso
e30c0f9247166190a793e6bd8c3828f1c05da7f414d72e4f1ae1c8154caae4b2  build/MeridianOS-x86_64-usb.img
```

**新旧 ISO 并不相同，不能用上一份 ISO 的运行结果代替。** 用 `sha256sum`、`cmp -l` 和只读 Python 比较两次构建；按 PE 目录解析调试记录、按 BIOS 安装布局验证内嵌映像和 POSIX `cksum`，并复算两张光盘 boot-info-table 的独立校验值：

- 三个原生 ELF、11 个启动二进制、早期映像、构建设置相同。82 对目标对象中 34 对相同，47 对仅 COFF 时间戳不同，剩余一对 module_services.c.obj 的代码及数据区内容相同。
- 普通与 Live 两个 PE 各自的文件头、.text、.data、.early、.reloc 都与旧版相同；普通 PE 只有 .rdata 内的 CodeView RSDS 标识差 8 B，Live PE 差 20 B（自身与内嵌普通 PE 的标识各差 8 B，内嵌 PE 校验值差 4 B）。两版校验值均匹配。
- 第一次媒体比对只按整张 Live PE 排除嵌入项，ISO 差异未完全解释，检查失败。按 Makefile 校正比对口径后，ISO 共 71 B 差异：Live 三份共 60 B、BIOS 镜像中另一份普通 PE 的 8 B、El Torito boot-info-table 校验字段中的 3 B；USB 共 40 B（两份 Live），BIOS 硬盘镜像共 8 B（普通 PE）。除此以外逐字节无其他差异。

```text
ISO boot-info-table cksum verified side 0
ISO boot-info-table cksum verified side 1
MeridianOS-x86_64.iso standalone_PE,Live_PE,boot_info_cksum= [1, 3, 1] different_bytes 71 unrelated_diff_bytes=0
MeridianOS-x86_64-usb.img standalone_PE,Live_PE,boot_info_cksum= [0, 2, 0] different_bytes 40 unrelated_diff_bytes=0
meridian-bios.img standalone_PE,Live_PE,boot_info_cksum= [1, 0, 0] different_bytes 8 unrelated_diff_bytes=0
IDENTICAL_EXCEPT_RSDS_AND_DERIVED_CHECKSUMS
```

## 前序候选和复现命令

- 基线 `b4fde99a9c2d7f09bc423da92e91214c595ba621`。只提取单层账本保护内部创建入口，树 `da5841d089a8817d589bf729a4ba016a25bc5b29`；再接受控父子和文档，树 `01032008249b91bce63e433bdc61aac83159075e`。独立检出按顺序 `git apply --check --index`、`git apply --index`、`git diff --cached --check` 和 `git write-tree` 复验通过。四份文档修改行共 24 条本地链接，其中 14 条锚点均存在；路线图所有 224 行复选框逐字不变。
- Linux x86-64 云容器，Rust 1.85.1，GCC 14.2.0，Clang 19.1.7。无虚拟化加速，不运行 QEMU；构建的 23 个 Python 用例包含模拟启动参数检查。固定归档构建工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，每档独立干净检出。命令：

```sh
make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_WAIT_DIAG=1 all check iso usb
```

- 干净构建通过，ESP PE 479,232 B，Live PE 1,024,000 B，距 BIOS 上限 1,031,680 B 余 7,680 B。已与 `d0836651c8039388ccf9d910cc0cccf93d0bb735` 上相同实现的代码树 `0f11e0047e22ea0d48cfec255accc3b5dca3dfce` 用 `cmp` 验证双 PE、父/子/时钟 ELF、ISO、USB 均逐字节相同。下列仅为产物 SHA-256，不入库构建产物。

```text
baacb74b527fc18fd2ba05372aee2d2ae3cc1ead0d3b82a06d8b4d5122fa5f7e  build/esp/EFI/BOOT/BOOTX64.EFI
4fbe1320deb7a5533b7d1e2eafa030c460dcdf5e8cd5273d5ca13c270680c5bd  build/live/BOOTX64.EFI
9f32d3c88366b9283b21c8f5c719971a3e049f2d90bf2fcc827180d7016b745e  build/MeridianOS-x86_64.iso
29951d89e0ce02636e5f02da3bbffd9462cd25ccef71e69477f227c6b39aef8d  build/MeridianOS-x86_64-usb.img
b42b96bf85e8f9984032b373ddba9d4e6e6719de32931682982b3cbe56df2738  build/native-child.elf
7c07fa26110324b22f40602efae1c45cee6dae7fc6501954215991a541a6fa15  build/native-clock.elf
13b47a1b48c5ccc0bd0a78580111dbe3a722f26e5a82a494c0aa7b409309bc24  build/native-parent.elf
```

- 对象轮换：同一构建目录下，固定 `PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1`，令 `NATIVE_WAIT_DIAG` 按 0→1→0→1 轮换，逐次构建 `build/obj/src/kernel/{process,sync,module}.rs.obj`，用 `nm -g --defined-only` 和 `sha256sum` 核验。两个 WAIT 导出仅随开关出现，时钟导出始终保留，三对象均在每次切换后正确重编，同态散列一致。用 `make -n` 检查未开门、非法值 2、与 EARLY_RUN=1 同开均得到预期的显式配置错误。
- 目标验证：以 `rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=s --target x86_64-unknown-uefi -C no-redzone=yes` 逐档编译 `src/kernel/process.rs`。基础、服务、原生上下文、加门、加 WAIT、再加句柄、再加服务七档均通过；只是对象编译，不当作七套来宾或 IPC 正例。

## 等待和回收

在干净候选树用独立宿主夹具运行 `bash "$FIXTURE/run.sh" "$NEW_OUTPUT"`，两个配置分别用 GCC + UBSan 和 Clang，每组都用项目的 ABI 解码、进程和地址空间账本、IPC 主体、调度器、用户帧及真实映像、参数区。宿主上下文切换用 ucontext，CPU 交接用受控的硬件返回替身，时钟由夹具推进；不执行用户指令。第二档启用私有句柄、IPC 事件/发现和 TTY 调度预算。夹具 SHA-256：`wait.c` 为 `faa57eeac3e24c008b8fd122579bbce032db5f9acb42868c28eaf41c3911a3d2`，`run.sh` 为 `e3da7ef1dae6c53b9703aac63fd50f468048bae9dad68d0eb670cb4bb0bc022c`。

两对并行，14 轮、7 组：正常等待、取消后再等、到期后再等、栈资源不足后重新创建、释放延后两次再收、父先退孤儿交接、已就绪优先于过期期限。四组均通过。每组 196 对启动，168 个子结果交付给父方且再次收取返回 CHILD，另 28 个孤儿由监督者处理。零和 UINT32_MAX 均按完整位型验证。420 次启动区准备含回滚重试；4,200 个映射帧和 420 个主体全部归还。以下为**每组**的关键结果：

```text
PASS parents=196 children=196 ordinary_waits=168 repeated=168 zero=57 max=55 orphan=28
PASS wait_calls=784 polls_again=168 already_due=168 timed_out=28 cancelled=56 wakes=140 spawn_rollback=28 cleanup_deferrals=56 headers=420 switches=826 frames=4200/4200 principals=420/420
WAIT_HOST_PASS
```

## 失败、修正和复验

- 初次最小抽取夹具未加载工具链，未执行到编译，加载固定工具环境后通过。最初目标对象检查因 Trace 可见性与导出函数不一致被拒绝；修正为同一 crate 可见范围，保留 `-D warnings`。
- 试构建树 `c9b3b1a7bdd917dbbe2686a57b761baa06d591c4` 的 Live PE 为 1,036,800 B，报 `PE exceeds the BIOS payload limit (1031680 bytes)`，没有启动此版本。测量 15 个候选对象的 `-C opt-level=s/z` 后，仅对 WAIT 档复用句柄档的 `sync`、`module` 紧凑编译，未抬容量也未关闭模块。修正试验树 `0836e7512552e426b47311c0f33d773af4830ac2` 已通过。
- 首次宿主 WAIT 夹具枚举 READY 与调度器同名而未编译，通过把夹具枚举改为 READY_FIRST 消除冲突。最终子方 INFO 声明 WAIT（0x2f），已按最终源码重新构建和跑四组宿主测试，不以试验树替代。

## 共用进程创建的单层保护抽取（宿主）

2026-12-26，Linux x86-64 云容器。对应源码基线 `d0836651c8039388ccf9d910cc0cccf93d0bb735`，只抽取 `create_locked` 的代码树 `b06d9f4cafb416ebad276ddd214417978d9cc334`。仍仅由原有授权调用方取得一层账本保护后交给创建函数。未改变公开接口、未启动任何来宾或用户指令。

使用原私有句柄批次的宿主夹具，在本地独立检出运行 `bash "$FIXTURE/run.sh" "$NEW_OUTPUT"`，随后用 `rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=s --target x86_64-unknown-uefi -C no-redzone=yes` 编译 `src/kernel/process.rs`。六档：基础、服务、原生上下文、加门、加门与句柄、加门与句柄和服务。Rust 1.85.1，GCC 14.2.0 和 Clang 19.1.7。四组宿主用例与六档目标对象均通过。每组 128 个通道、256 个进程主任务、7,417 次提交、7,313 次接收、104 条关闭清空、2,959 个映射帧和 398 个主体均归还。

```text
PASS grants=257 revoked=128 stale_close=230 full=129 empty=77 timeout=129 cancelled=26 blocked=1867 preempted=824 switches=4055 waits=256 frames=2959/2959 principals=398/398
CHANNEL_PASS
LOCKED_PASS
```

## 全量原始日志 SHA-256 和结论

- `01-locked.log`，初次环境未加载，失败：`bf8b916fffdb22028b77b629d1fb0cfff7f449a0976893f87e135c6c8dc1e97b`。
- `02-locked.log`，最小抽取四组宿主及六档对象，通过：`43e8b45ed7afa6a7f95d8bf1072c9285aaa84e506b365b4f8f0e5a957c85b1b5`。
- `03-objects.log`，Trace 可见性检查失败：`1c95df1583222bf3ac6831a5858236ec231c1fed5fa2b74bbc317e28df841fb9`。
- `04-objects.log`，修正后七档对象通过：`e2c9df4cbd824a03a22d1b2986206896e3d46f7fa288a942d3d6051c70f86e1f`。
- `05-build.log`，初次 Live 超限，失败：`e2ba3cabc7a342a680b9a2997ecea2d242d9143798e682aea08420f81c6b097f`。
- `06-sizes.log`，15 对象体积比较完成：`13a7910b4ddbd4de4711b1e9ff84c3e758ba06e5a8ff7261bdc2e123e23102c0`。
- `07-build.log`，尺寸修正后干净试构建通过：`cf3b5178c224f2e4c7554d1476523532725d793a4c673586cc1ef72c52c057f0`。
- `08-host.log`，夹具 READY 重名，失败：`a94819c3c14bebee7c44ac40731c56e64618c1df1a11eb755148f626a560e9cb`。
- `09-host.log`，修正后四组宿主通过：`8c749375ee45d490c43447dd42327b0730b1626342b5bbbb3f620c98a3374ce5`。
- `10-build.log`，调整子方 INFO 后旧基线干净构建通过：`e4e484d5f9c89e786ea97ea0207bc5ee3579e4f545fd015b5856ac9b4b66de49`。
- `11-host.log`，旧基线最终代码四组宿主通过：`1ccf085f22173463efedc305c9802b591af2912c6fa679b408083fdb937160c7`。
- `12-build.log`，b4fde99 新基线干净构建通过：`668b8cc6843f93cd0ba0b895dbc870268889a8c34886dbd92bf6db82b01e8795`。
- `13-host.log`，b4fde99 四组宿主通过：`4c022076d62a5606531ec4a9fa29bca582ccba60948ec53d60b74fff40748ae9`。
- `14-verify.log`，产物等价、独立应用及文档检查通过：`e1b8d79cd83e4976d8d676286edcc16a0476b60f49ba0daca826dd7a6ea388f1`。
- `15-config.log`，三项配置拒绝、四次切换通过：`12d2b27948263ed695a55baf846a7e4542dd4e8f59598b39bf7cead673c1ce80`。
- `16-objects.log`，七档对象终验通过：`e2c9df4cbd824a03a22d1b2986206896e3d46f7fa288a942d3d6051c70f86e1f`。
- `17-build.log`，重基后干净构建通过：`fe84010572a9e15be28d7584a95100dba0ab063635b3db32d0342459c61640c2`。
- `18-compare.log`，逐文件初比发现差异，转分段核对：`20c319c216f3a98ba618abb50e41bdd0aeae573805805591115554b5bea5e530`。
- `19-host.log`，重基后四组宿主通过：`3411ccdac449d54559d55b69c6cb7620c1b9cbe180acb00ac126ba18c4821ff7`。
- `20-rebase-verify.log`，重基范围、文档和宿主计数核验通过：`4b8c27d6417b5704101e5b923d708902dbba44f56fda9423bc41fcd1674f1f6d`。
- `21-segments.log`，双 PE 闭合，首轮 ISO 比对失败：`c62d1a8bbe58b6b4228b742938a027b092eff61ceaf84111d7d3b922fa99133b`。
- `22-precise.log`，修正媒体核验口径，校验字段及所有差异核验通过：`19d60f4d72a1bd6a64f1aaa7ed29715e48e78f2d11ad9f46045e6e90261f7eef`。
- `23-coff.log`，82 对中间对象分类比对完成：`819a52bfb84daabcc22afd2b86c477790ddea7a517d1089007b1dfd48448b1f7`。

## 真实双固件父子等待核验

两轮均为隔离 q35、单核 TCG，SeaBIOS 与 OVMF；只读 Live 光盘，无数据盘和网络。由 QMP 查询只读状态、读写统计，截图与关机退出，运行前后 ISO 摘要一致。第一轮为 b4fde99 后的实体，第二轮为主仓最终源码树 86a47ddd3cfadbec5df591968d042f2eff797176。正常控制台只收父；实际子结果从子交给父，不是监督者代收。两轮未启用时钟诊断或用户 IPC。

| 轮 | 固件 | 父 PID | 子 PID | 父调用数 | 子调用数 | WAIT 唤醒 | 实收退出码 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 初版 | bios | 1 | 2 | 7 | 11 | 1 | 2147483650 |
| 初版 | uefi | 1 | 2 | 7 | 9 | 1 | 2147483650 |
| 最终 | bios | 1 | 2 | 7 | 11 | 1 | 2147483650 |
| 最终 | uefi | 1 | 2 | 7 | 6 | 1 | 2147483650 |

实际父进程先收到完整的 32 位退出值，再次等待返回未找到可收的子进程；不存在退出由控制台代收、迟到或超时。TTY 就绪时回收 2，sched 后回收 4；双终端切换、关机正常。截图显示维护行为；WAIT 结果以真实串口日志为证。最终 SeaBIOS 摘录：

```text
NATIVE: wait parent=1 reason=257 exit=2147483650 child=2 calls=7 child-calls=11 wakes=1 result=1 code=2147483650 repeated=1
SCHED demo PASS
```

| 全量文件 | SHA-256 |
| --- | --- |
| 初版 bios serial.log | `36015c9e289c2c16818ce9a52cf25d216374123ff9f92af30f71dd9c17eba9ef` |
| 初版 bios kernel.log | `7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81` |
| 初版 bios qmp.log | `856d75c7961c11d8373db3e67939dab4d9a3356854e1123dfe641fea2bf6e044` |
| 初版 bios screen.png | `a1edc01bbe61794ccf09847793db023db0367ee4ab98f39866c52beee74917ee` |
| 初版 bios results.json | `09faff509d1fa8bff0b8802bfa42270bbbb707a4ac62ed94014edf370032026c` |
| 初版 uefi serial.log | `a37cc07bf90b885b3a2f879aa25dcd6ed60e0bc669d1bb68d2dd1bfea14b4bd0` |
| 初版 uefi kernel.log | `f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb` |
| 初版 uefi qmp.log | `9356793caf2580d058c6a8854ddde1d4526c6bbc0f929979f295ab9caa8ab0e1` |
| 初版 uefi screen.png | `83879a50e0ecc1dcdb592902178741a0fce4e296ebb07592fee1b9588aa0cb58` |
| 初版 uefi results.json | `97029269ff7c74d5c66be44d32618274315cc27b5decafe816fe5919284f706b` |
| 最终 bios serial.log | `178d0cbc4be7df46c387a56b5f062710cfa3488297cf6736e1f574c388a28ebf` |
| 最终 bios kernel.log | `7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81` |
| 最终 bios qmp.log | `4f11ec2e5c35deb391220086eb5c5e49e9836bf5823af043ed95875aabc552d8` |
| 最终 bios screen.png | `c84edf533876cb5f81f54779f43b164242154288d530a0384e3c9115204dddc7` |
| 最终 bios results.json | `0bbc28b1abd3a70df59bb34a2e8d0c48c2cd548f9a56fac71b2ecf4448c33eba` |
| 最终 uefi serial.log | `b91502ae2779601899010db836b37e1aa577577a06702a7addf4506778226b10` |
| 最终 uefi kernel.log | `f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb` |
| 最终 uefi qmp.log | `1144c326c74bb6c196d91c184a314fd337ce353bf9e02ca5f8fe3f56820aa398` |
| 最终 uefi screen.png | `0f6cfe547496706ecc632906dbd482536eb85309b3e3a5bc7600de0d54c9b8cd` |
| 最终 uefi results.json | `e0e683af0bfa027187390fd5712b3ab431618f38cf8d4aaa6d084179313a246e` |
| native-wait-guest.py | `e0a12655117eb80b8ba9df29b410caaa96e3f9f0c2654c3740e9562064f65efb` |
| native-wait-run.log | `fac3683753cb600ff6242e5b0943f06ec0ed93d5b982d0174bb57c17a8550149` |
| native-wait-final.log | `3683b863fe30b08267df6714f357717dccaa402a2c844f1d50e0d08cb4bc5f2a` |
| native-wait-final-preflight.log | `fa09563d237df0900e205ba93f2fc8122e6cbb61865c5257689c9f0361585886` |

范围仅限显式授权的内建父子，不证明一般程序启动、普通用户登录或 Shell。
