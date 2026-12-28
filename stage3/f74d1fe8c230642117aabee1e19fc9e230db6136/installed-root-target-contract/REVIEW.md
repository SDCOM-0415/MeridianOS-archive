# S3-BOOT：严格接收与最小目标目录的边界（仅源码对照）

- 2026-12-28，Linux x86_64 云容器，Python 3.12.16、Git 2.56.1，不涉及加速。主仓 fbd96bd59add31ec94ca4ba2aff168fd92e6c027（树 f4dd51b2141409ae880133c230bff29861edcd1f）。
- 源码依据：`git show <SHA>:<path>`，`rg -n 'root-layout|root-stage|home-choice|verify-system|LAYOUT|mrdargs' src/resources`，`rg -n 'ROOT_B|home_block|entries.chain|read_only' src/kernel/{ext4_mount,ext4_system,installed_view}.rs`。Python 以只读 Git 对象抽取固定表、模式和祖先，内存对照文档并将单段候选差异传给 `git apply --check --whitespace=error -`。未改动检出。
- 接收树：`src/resources/resources.mk:675–699,784–798` 的 6 个资料目录 + 4 个文件（含预览）并非系统树。`system_manifest.rs:28–45` 的 16 行（含根目录）与 `docs/installed-system.md:234–249` 的路径、类型、权限及角色名称顺序逐行相符。`system_package.rs:84–139` 固定目录枚举，接收时再加 0444 的系统清单副本，只有命令档另收 0555 的 mrdargs。不能在接收树创建 /home、/root。
- 目标映射顺序：按 LAYOUT 父先于子 → /usr/share/meridian/system.manifest → 仅命令档 /bin/mrdargs → 独立目标的 /home（0755）、/root（0700），目标均 0:0。静态对照 17→19、18→20，路径唯一、祖先先于子项。计数是最小映射，不包含另一个卷根、格式化器自带条目或另行核准的其他数据。现有独立双卷预检与命令档互斥（`ext4_probe.rs:19–22`），不能把 20 项说成同一个来宾遍历。
- `ext4_mount.rs:52–75` 仅 B 底层 /home 强制空；新制备时 /root 为空是初始策略，并非拒绝一切非空 /root。A 不需要另一卷；B 同受控只读盘另一个分区的卷根为 0:0、0755，未能匹配则不发布、不回退（`installed_view.rs:76–104`）。预览只给建议，接收只校核，未找到既有非部署目标生成接线点。现有主题文档分别描述了输入与实卷，但没有明确禁止原地补齐，因此仅备一段说明，不添加产品工具。
- 将来非部署测试（尚未运行）：只在内存中传入规范路径/类型/模式元组，不含文件字节或部署记录。对 A/B、普通/命令档做无副作用投影，逐项核对前述顺序、源元组不变、目标不共享可变对象；把 B 独立 HOME 标记为缺失应无结果，不改投 A，不修改接收清单。
- 对照通过：候选文档仅增一段，四个引用可解析，代码围栏不变，差异检测通过。仅核对源码常量与文字；未执行严格命令、未接触任何交付件、未生成目录树/介质，也未核验实际文件所有权、写入、硬盘启动或来宾。不得据此勾选路线图。
- 静态对照日志（两次同输出）SHA-256：ef8b810bf1128c7a1e34054977127783977e90834469a3bb5d237bb5571ebc43。

发布复核：主题说明已合入主仓 `f74d1fe8c230642117aabee1e19fc9e230db6136`（树 `3a41c0c15f2f876d7ddd997e1b84dd1b5758e91a`）。在最新干净检出独立校验 `git diff --cached --check`、四个本地链接与代码围栏不变；仅更改主题文档。
