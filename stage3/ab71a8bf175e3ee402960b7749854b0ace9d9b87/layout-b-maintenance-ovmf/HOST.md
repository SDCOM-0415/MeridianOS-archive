# 布局 B 维护样本：宿主复核

2026-12-28，Linux x86-64 非特权容器；主仓 `ab71a8bf175e3ee402960b7749854b0ace9d9b87`。沿用[此前布局 B 宿主测试](../../0c3b1116d44f83c38aba7e80b0f5bee5d9a0fd0d/layout-b-home-carrier-host/HOST.md)的合成 ID、工具和非 root 解包条件。Rust 1.85.1、Python 3.13.5、e2fsprogs 1.47.2、mtools 4.0.48、dosfstools 4.2。私有测试副本仅适配格式化工具路径、库和属主检查；原 `Carrier` 和 `materialize` 制备、同步及读回。没有正式接收、部署材料或挂载。

```sh
export SOURCE_DATE_EPOCH=1798050328
python3 fixture.py "$clean_src" "$E2FS_PREFIX" "$public_maintenance_efi"
# 取上一步新生成的临时目录（含 paired/uefi.raw）及该次整盘 SHA-256
bash readers/check.sh "$clean_src" "$fixture_dir" "$fixture_sha256"
```

仅用干净源码自行构建的公开默认维护 EFI 绝对路径。本次脚本固定 476160 B、SHA-256 `ae870d7945227e5274fd0744f135c4deab7c40057d23a2d8b08e30e0f36e3d98`，另查无 `.mrdroot`。原脚本精确重放须有相同字节；不同构建路径可能改变摘要，等价复核须先独立核实并记录新维护构建的长度、摘要，仅在测试副本替换这两个钉值，不取消检查。ext4 元数据亦可跨次不同。

- 宿主通过：201326592 B，GPT 主/备头和表 CRC `a74e4201 / 2e50d3f2 / df5eee0d`，唯一 EFI 逐字节取回，`fsck.fat -n` 933/124896 簇。两卷 `e2fsck -fn` 和 `debugfs` 通过；ROOT 仅含示例文本和空的 `/root`、`/home`，独立 HOME 卷根仅有点项。
- GPT 7 次查询、35 次元数据读取。GCC 14.2 + UBSan、Clang 19.1.7 两档宿主读端均见：空 HOME 的**普通探测**返回 `Corrupt`、UUID 清零；**专用 HOME 探测**通过。ROOT 264 块、HOME 261 块分别固定再核对，另一卷读取失败时均拒绝。只说明读端差异，不代表来宾已挂载。
- 整盘读回前后 SHA-256 `172e18c590bfd7a8c5d261d844d45ab24cd5c986662c1764ecd4532e8b2ca082`。制备和读端完整日志仅留 SHA-256：`a93ca6ee531e7f5ddccc5522eabf7a2c5e82a97331d6f6b185ab15f37b60ee0c`、`24a69e0705c1ad5cc969c495a5b879276020d830a55f78a95f88699ae40395ce`。无宿主画面、二进制或镜像归档。
