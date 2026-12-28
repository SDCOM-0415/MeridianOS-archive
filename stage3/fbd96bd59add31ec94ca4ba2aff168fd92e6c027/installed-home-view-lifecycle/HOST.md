# D-029 只读部署：HOME 路由、视图发布与失卷时的快照生命周期

2026-12-28，x86-64 Linux 隔离容器，纯宿主。**本次无主仓改动。** 基线 `2ce58f4cbad04bcba6a46948fc2f30a03d5e76f9`（树 `74d490253cfc149b60586298bdeefc70d3c0b2cd`）；同步后在 `fbd96bd59add31ec94ca4ba2aff168fd92e6c027`（树 `f4dd51b2141409ae880133c230bff29861edcd1f`）复核，结果相同。后者修改了挂载诊断和文档，不改变这里被测的选择器、只读视图与 VFS。

## 实际测试范围

在主仓干净检出根目录执行 `bash <本记录目录>/check.sh`。宿主须具备主仓 Rust 1.85.1 Linux、UEFI 和 x86_64-unknown-none 目标、Clang/LLD 19、GCC 与 UBSan。这里为 GCC 14.2.0、Clang 19.1.7。无 QEMU、加速、固件、介质或屏幕，截图不适用。

- `VERSION=dev SOURCE_DATE_EPOCH=1798050328 make REPRODUCIBLE=1 tools` 按主仓固定的 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 复核已预取的 11 个工具。用同一环境及选项构建 `build/installed-root/boot/reader.rs.obj`、`build/installed-root/boot/vfs.obj`。五个静态目标仅用于项目要求的编译期摘要，未执行、封装或部署。
- 宿主分别编译未修改的 `src/boot/installed/reader.rs`（含 selection、installed_view，启用 os_installed_selection、os_installed_defaults，仅用于观察代次）和 `src/kernel/vfs_read.rs`（含 vfs_dir，启用 os_installed_selection）。`lifecycle.c` 为同步合成的只读清单、检查、访问及 BSP 上下文；每例在全新子进程内调用一次真实选择器，选择成功才尝试真实发布，再由真实 VFS 路由打开和关闭。未用裸盘、文件盘、真实账户或任何执行授权；记录仅为编解码用的无效部署样本，不代表已验证的 PE。
- 每个提交、每种工具组合均为 **314 例**：A 与 B 各 157。重复复核不作新增覆盖。Rust O2 + GCC O2/UBSan 与 Rust Oz + Clang Oz 均退出 0，无失败。

```text
layout=A stable=7 select=4 publish=6 prepared=7 before_open=42 provisional=49 confirmed=42
layout=B stable=7 select=4 publish=6 prepared=7 before_open=42 provisional=49 confirmed=42
```

1. A 仅 ROOT，B 为同一只读设备上两个独立分区。正常路径核对请求角色、选卷键和卷内路径：B 的 `/home` 变为 HOME 的 `/`，子项去除前缀，`/home2` 仍属 ROOT。普通未命中返回 NOT_FOUND，原视图与其他快照保持有效。按正常次序关完句柄、重复停用，代次为零，不再触发清单观察。
2. 每档 34 例启动前异常覆盖选择、选择后发布、PREPARE 后复核。B 缺 HOME、不再是原分区或文件系统、只读能力丢失、设备 epoch 改变、清单不可用、末卷确认失败等均不交付有效视图。A 对应检查唯一 ROOT。选择失败时输出清零。
3. 每档 266 例已发布后异常：打开前、合成访问返回临时结果后、末卷完成确认后三个时点，核查普通文件、目录及未命中三种结果。打开前失效不会到达具体路径；临时结果后失效没有第二次路径请求或回退。观察到失效后返回 IO，新句柄输出清零、原视图代次清零；每例原有两个文件和两个目录句柄只核对关闭状态，合计 1,064 次 STALE。未读任何失效快照或用户数据。

## 退出边界与限制

部署模块表不注册维护根或 DATA。正常 VFS 观察到 IO 后离开槽锁，依次终止视图、重置快照池；模块停用和部署读端的相应失败处理也已有配对清理。另两处仅调用 `os_installed_stop_v1` 的出口单独作源级核查：`inspect_namespace` 在同一 BSP 同步关闭启动快照、尝试归还引用，失败后停止；init 离场后的轮询用于回收任务，已撤销视图不会再提供存储采样或重新发布。未见正常保留快照的调用方，未向两个出口追加全局重置，也未验证异常引用归还失败后的回收。此段不是实际任务退出测试。

本测试仅补充只读存储层到 VFS 的生命周期，不证明实际块设备、GPT/ext4 内容、服务就绪、双盘独占、账户、普通登录、可写 HOME、保存或跨重启恢复。无用户态进程、无真实回调并发或硬件热插拔。未运行双固件，不勾选路线图。已对照 AGENTS、COMMIT、README、docs/{home,installed-system,roadmap,design,decisions,bringup}.md 和存档验收制度；不改主仓设计或验收状态。

## SHA-256

| 项目 | SHA-256 |
|---|---|
| check.sh | `49cc7a73ad8b7b7fd5bed31a3e0291cb7126f396ec9a4af4ac1ab483d961b33a` |
| lifecycle.c | `a23edb1df1362f5a22877f0767acea0a11dcfded3bceb53e4efe935159c92a24` |
| reader.rs.obj | `ba4ed96a6f1c16709a763242ef541a4f3c581da77dfecb8a118a36c4d310eaac` |
| vfs.obj | `d8dd115664485158315e20831c7b469e5aef59117961fd4503ef980bfada16c8` |
| 基线首次构建日志，成功 | `fc2b902284c27fceea555664b1ccb92116b51e71a4190f63d921c2643830f244` |
| 基线初测日志，成功 | `a65b53793ea95a50a2de89e0dbcb224e5c90fc4cbdff4be5f47d2ea8b4c96b9b` |
| 基线干净重建复测日志，成功 | `3811744f1057ab5cae5c56092980da83dcec3af98ef1045b6f73d795b997a1cc` |
| 扩入新基线后原提交复核日志，成功 | `d00d8b81dfb12b791df2214ed9d75a6cd7372d267f337cca41543aedfaca8d24` |
| fbd96bd 同步复核日志，成功 | `e76b95cd04843bfc642c2de51485b3ecf7d507b9a2467cc3180c17d8cdd5b810` |

发布复核：另一个干净的 `2ce58f4` 检出以冻结测试源复跑，两个工具组合均各通过 314 例，日志 SHA-256 `d00d8b81dfb12b791df2214ed9d75a6cd7372d267f337cca41543aedfaca8d24`。第一次调用恰遇测试脚本补充第二个基线检查，读到被并发编辑的脚本，宿主命令退出 127（日志 SHA-256 `101a18cc420166e793cbed66ce2ae04dcce4ed81039eee57a3d000fe1871a076`），未计用例或产品失败；固定副本后复跑成功。
