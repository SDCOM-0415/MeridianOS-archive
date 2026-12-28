# S3-BOOT：预制 UEFI 硬盘缺少哪一步

2026-12-28（UTC+8）｜主仓 `KSL-SERVER/MeridianOS`，`fbd96bd59add31ec94ca4ba2aff168fd92e6c027`，树 `f4dd51b2141409ae880133c230bff29861edcd1f`。Linux x86-64 容器，Git 2.56.1。仅核对公开源码，未构建、未启动。

**缺少的是从严格接收树生成并回读独立启动目标盘的交付步骤。** 当前主仓既没有该生成器，也没有对应的硬盘目标。不是少接一块盘，也不应放宽接收树。只读视图成立、程序配对、服务获准启动及用户登录是不同的验收点。

## 现行决定

- [D-021、D-025、D-029](https://github.com/KSL-SERVER/MeridianOS/blob/fbd96bd59add31ec94ca4ba2aff168fd92e6c027/docs/decisions.md#L112-L118)：A 与 B 都是一棵目录树。UEFI 仍需 ESP。两固件共用同一部署 PE 与现行交接，卷标识来自独立预配置，不得从候选盘反推。首版记录使用 GPT + ext4。
- [路线图 S3-DISK](https://github.com/KSL-SERVER/MeridianOS/blob/fbd96bd59add31ec94ca4ba2aff168fd92e6c027/docs/roadmap.md#L547-L561)：UEFI 优先 GPT + FAT32 ESP。Legacy 保留现有 MBR；GPT + BIOS Boot Partition 待引导器具备能力后另验。现行裸盘二阶段位于 LBA 1–32，PE 始于 33，正与 GPT 主头及分区表 1–33 冲突，不能将该前缀叠加到 GPT。**不为 UEFI 强加 Legacy 预留区**，不变更阶段 2。

## 四处接线依据

1. [构建与暂存：resources.mk](https://github.com/KSL-SERVER/MeridianOS/blob/fbd96bd59add31ec94ca4ba2aff168fd92e6c027/src/resources/resources.mk#L675-L799)。`root-layout` 的 TSV 列出 `/root`、`/home`；`root-stage` 只物化三份资料和父目录；`root-stage-check` 要求恰好六目录、四文件（含预览），添加上述任一目录会被拒绝。同文件 496–559 行的部署目标只做 El Torito 光盘与 FAT16 引导映像，不提供 GPT 硬盘。
2. [严格接收：system_package.rs](https://github.com/KSL-SERVER/MeridianOS/blob/fbd96bd59add31ec94ca4ba2aff168fd92e6c027/src/resources/system_package.rs#L69-L138)。基础五程序档的 MRDSYS 有 16 个固定节点，接收树另有第 17 项 `/usr/share/meridian/system.manifest`。逐目录检查会拒绝额外子项，包括 `/root`、`/home`。这是封装输入限制，**不是禁止实卷有这两个目录**。
3. [实卷目录检查：ext4_mount.rs](https://github.com/KSL-SERVER/MeridianOS/blob/fbd96bd59add31ec94ca4ba2aff168fd92e6c027/src/kernel/ext4_mount.rs#L49-L76)。发布前要求 ROOT 上已有 0:0 的 `/`、`/home`（0755）和 `/root`（0700）。A 的 `/home` 是普通目录；B 的底层挂载点必须为空，独立 HOME 卷根另查 0:0、0755。因此只复制严格接收树仍不够。
4. [只读视图：installed_view.rs](https://github.com/KSL-SERVER/MeridianOS/blob/fbd96bd59add31ec94ca4ba2aff168fd92e6c027/src/kernel/installed_view.rs#L75-L86)。要求一块不可变只读盘；B 另分区而非另盘。`ordinal == 1` 指设备序号，不是 GPT 分区号。现有 `partuuid.rs:161–260` 已查保护 MBR、双表及重叠；`home_provider/volume.rs:46–77` 的同盘几何还绑定租约和写入条件，不能把它当成只读启动的许可。

## 拟接线位置（未实现）

在匹配构建的严格 `mrd-installed-programs verify-system` 全部通过之后，由独立交付层在**新目标**放置已核验内容，不回写接收目录，不改 MRDSYS。目标另建上述两个目录；按 A/B 选择 ROOT 内目录或同盘 HOME 分区。同一盘 FAT32 ESP 使用同一已独立核对的部署 PE，不能换成 Live 或维护 PE。交付前还需从成品回读 ESP 文件、两份 GPT、卷标识、系统树和属主权限，核实受限 ext4 每卷已分配块含元数据不超过 512。几何符合或内容匹配均不产生授权，也不能证明硬盘可启动。

只有在独立交付条件具备后，才可另验隔离单盘、断开其他介质的 OVMF 冷启动及 A/B 根视图。Legacy、服务及登录须分别验证。本次未接收或使用任何部署材料，未生成 ISO、磁盘镜像或截图（含 PPM），未接触块设备，未运行 QEMU；无路线图勾选。

## 复核方式

在对应主仓提交根目录执行下列只读查询。此次输出 64 行，完整输出 SHA-256 为 `fdb15ccd0ccd8ea73e4004a5d30512c6b61c54021bfc12b0aad5f60cbf09b50f`，关键结论见上文。此哈希仅对应源码索引查询，不是构建或来宾验收结果。

```sh
{
git rev-parse HEAD HEAD^{tree}
git grep -nE '^installed-root-|/home|/root|mrd_layout_files|mrd_stage_file|required=' HEAD -- src/resources/resources.mk
git grep -nE 'MANIFEST_PATH|pub const LAYOUT|dir\("|unexpected entry|LAYOUT.iter\(|tree\(&manifest|for \(name, mode\)|name == b"home"|inventory.count == 1|CAP: usize|table_end = 4' HEAD -- src/resources/system_manifest.rs src/resources/system_package.rs src/kernel/ext4_mount.rs src/kernel/installed_view.rs src/kernel/installed_io.rs src/kernel/ext4_probe.rs
git grep -nE 'GPT_EXT4|first < 34|sectors - 33|p.slot == q.slot|matches!\(\(self.scope|UEFI.*ESP|BIOS Boot Partition' HEAD -- src/resources/installed_root.rs src/kernel/home_provider/volume.rs src/kernel/partuuid.rs docs/roadmap.md
} | sha256sum
```
