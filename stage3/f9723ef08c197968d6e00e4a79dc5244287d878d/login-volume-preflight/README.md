# 3A-4：受保护登录卷空目录与格式预检

2026-12-28，Linux x86-64 非特权隔离容器，宿主测试，无虚拟机、加速器或设备。主仓提交：`f9723ef08c197968d6e00e4a79dc5244287d878d`，基线 `7c638e0e1af06fd3e89a6c33b851e3543e466ccc`，受测树 `02fc47ffc4eef5b42dbfe85263988af8e983a1d3`。Rust 1.85.1、Clang 19.1.7、Make 4.4.1、Python 3.13.5。构建工具按主仓固定提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 复核。

**通过：** 仅限独立惰性文件的格式化步骤及宿主回读、接收器拒绝和构建回归。**未验证：** 正式接收器的成功制备路径。此容器的固定 `/usr/bin/sha256sum` 所有者为 65534，缺少 `/usr/sbin/{mke2fs,debugfs,e2fsck}` 和 `/etc/mke2fs.conf`，不能作为受信制备环境；保持原守卫。未提供、读取或生成实际计划、部署批准、账户、口令、创建标识或登录凭据；未进真实固件、挂载、会话或用户态。不代表形成了可登录介质或通过阶段验收。

## 复现

在两个独立干净检出（原基线与候选）使用同一工具链。以下 `evidence` 指存档中本目录的绝对路径，`reference` 为基线检出根；`E2TOOLS` 指另行验证的独立 e2fsprogs 1.47.2 前缀，测试只对临时目录内新建的普通文件调用它。不可把该前缀注入生产工具。

```sh
export VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328
export PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1
export NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1
export INSTALLED_AUTHORITY=1 INSTALLED_LOGIN_FILES=1 INSTALLED_ROOT_IMAGE=1
make -j2 tools installed-root-tool installed-root-programs build/obj/src/kernel/ext4_probe.rs.obj
# 候选上的开关回切（下述两项工具均在候选目录中运行）
make -j2 INSTALLED_LOGIN_FILES=0 installed-root-programs
python3 -B "$evidence/run.py"
make -j2 INSTALLED_ROOT_IMAGE=0 installed-root-programs
python3 -B "$evidence/run.py" --login --no-image
make -j2 INSTALLED_DUAL_IMAGE=1 INSTALLED_COMMAND=1 installed-root-programs
python3 -B "$evidence/run.py" --login --dual --command
make -j2 INSTALLED_DUAL_IMAGE=1 INSTALLED_LOGIN_FILES=0 installed-root-programs
python3 -B "$evidence/run.py" --dual --cli-only
make -j2 installed-root-programs installed-root-tool
python3 -B "$evidence/run.py" --login
# 同配置旧行为逐对比
(cd "$reference" && make -j2 INSTALLED_DUAL_IMAGE=1 tools installed-root-programs installed-root-tool)
make -j2 INSTALLED_DUAL_IMAGE=1 installed-root-programs
python3 -B "$evidence/compare.py" "$reference"
python3 -B "$evidence/run.py" --login --dual
make -j2 all check
```

`run.py` 对正式 CLI 只做缺失或畸形输入拒绝检查，另在临时副本末尾附加独立测试模块，以同一构建的真实指纹编译宿主测试程序。惰性正例使用私有配方生成器和实际回读库，正文都是惰性文本，清单位置填非 MRDSYS 字节。单测执行器用外置工具，不变更接收器、构建核对或执行器守卫；另以内层惰性输入复测未改动的受信执行路径：本环境中 A、B 都在制备首卷时拒绝并清理。脚本不导出卷、镜像或输入副本。

## 关键结果

| 惰性夹具 | compat | 已用 4 KiB 块 / 512 | 后续至少再需 | 结果 |
|---|---:|---:|---:|---|
| 原 ROOT、原独立 HOME | 0、0 | 279、261 | 不适用 | 原读回接受 |
| A ROOT | 8 | 281 | 3 | 通过 |
| B ROOT | 0 | 281 | 2 | 通过 |
| B 独立 HOME | 8 | 261 | 1 | 通过 |
| A 沿用旧建目录次序，只加 EXT_ATTR | 8 | 281 | 3 | fsck 通过，预检拒绝 |

- `/root`、`/home`、`/accounts`、`/credentials` 分别为 inode 11、28、29、30，模式 0700、0755、0700、0700，空且属主与组均为 0。额外普通程序档 ROOT 多占一块，后三个目录编号各加一。旧顺序把释放的 inode 11 分给 `/home`，达不到私有 A 读端要求的 12。B 独立 HOME 仅证明存在编号至少 12 的空闲 inode，不表示普通 mkdir 会跳过 11。
- 两个受保护文件各按一个数据块预算，用户目录一个块；所需行内属性不另耗块。本次没有创建或验证实际的 `trusted.meridian.home`。未占用任何将来的编号。
- 另 7 个通用检查仍成功的惰性反例均遭拒：目录权限放宽、错误 UID、锚点非空、被遮盖目录非空、独立卷多嵌一层 home、已有无关 user 属性、管理员目录权限放宽。每个正样本还拒绝短一字节、错误 UUID 和五种元数据单字节改变。回读成功和上述拒绝后均无暂存目录。
- 只读输入实际核对 1 个正例、8 个反例（长度、链接、路径替换和四种模式），另拒绝工作区 0750、不同属主及设备的预期元数据。三个既有输出名、同名暂存物和含哨兵的原目录均拒绝并原样保留。代码审阅：先验独立计划、PE、内嵌 early、清单、每个文件及其目录，才分派到预检；预检分支不调用发布。旧目标选择、工具守卫及 GPT/FAT/Legacy 源码未变。
- 旧版与候选同一双固件构建运行 33 对旧选项（含 A/B 几何、异常参数和无效计划）：退出状态、标准输出及错误逐字节相同，inotify 记录零创建。19/20 项布局的原惰性内存流分别为 15,872/16,896 字节，逐字节相同。每轮 `run.py` 对通用及严格 CLI 另核对 32 次拒绝，无瞬时创建和重命名。不是已签发输入的正向 CLI 验收。
- 旧版与回切后 `kernel.base`、部署 `ext4-system.obj`、维护 `ext4_probe.rs.obj` 分别逐字节相同。5 个宿主测试程序和 23 项 Python 单元测试通过；未启动 QEMU。以 `rustc --emit metadata` 核对新配置缺少宿主读端、混入日志或目录诊断、缺少严格接收器均拒绝，`make -n INSTALLED_AUTHORITY=0 installed-root-programs` 也明确拒绝。主题文档新增六个链接/锚点与代码围栏、`git diff --check` 通过。

## 失败记录与范围

基线 `installed-root-programs` 目标没有生成维护读端对象，首次附加取摘要报文件不存在；单独构建该对象复核成功。第一版夹具在故意添加嵌套目录后仍断言 inode 11 为空，断言失败；仅将空闲断言限定在规范空卷正例，另保留嵌套目录必须拒绝，修正后各档通过。正式路径缺少受信工具的拒绝是环境限制，不能据隔离工具的通过改报正式成功。无界面，不附截图。各轮完整日志仅留 SHA-256 和结论，见同目录 `checks.txt`。
