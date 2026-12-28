# Debian e2fsprogs：从标准输入制备普通 ext4 文件的独立实测

2026-12-28（UTC+8），Linux x86-64 非特权容器，主仓上下文 `af1209dfeb204e9812fccb5f91cbe6538757dc1e`。不改源码，不运行虚拟机或真机，无截图，不接触块设备、部署输入或登录。本测试**不满足接收器的固定系统工具路径、属主检查或独立核准前提**。

独立测试使用已核验的 Debian trixie amd64 软件包 `e2fsprogs 1.47.2-3+b12` 解包工具，以及执行环境中已有的 `libarchive.so.13`。将单个合成文件放入 ustar 流，经 `mke2fs -d -` 制备一个新建的 16 MiB 普通文件；`debugfs` 回读逐字节一致，`e2fsck -fn` 通过，测试后删除临时卷。没有测试正常安装的 Debian 宿主或 Meridian 正式根卷形状。

用已独立核验的绝对解包目录复现：`bash probe.sh /absolute/verified-prefix`。对将来独立制备的 Debian trixie 宿主，[e2fsprogs 文件清单](https://packages.debian.org/trixie/amd64/e2fsprogs/filelist)和 [coreutils 文件清单](https://packages.debian.org/trixie/amd64/coreutils/filelist)显示固定五项可从标准包安装。[Debian 把 libarchive13t64 列为可选 Suggests](https://packages.debian.org/trixie/e2fsprogs)，[mke2fs 手册](https://manpages.debian.org/trixie/e2fsprogs/mke2fs.8.en.html#d)说明标准输入制备所需的运行库。实际使用前必须在目标宿主上重新验证。本次不安装或制备其他执行环境。

```text
probe.ext4: 13/4096 files (0.0% non-contiguous), 2358/16384 blocks
Recovered marker SHA256: 6b0882d0f317b6d62fe0b433c07816779985f0f20adc42d6407ca796b4c5c42a  readback
Disposable ordinary probe: PASS
```

完整一次运行日志 SHA-256：`14fde6dfadaa69a6b7444d6003263118a2e1854c3cfaf783facb9e48cc4705fd`；只存关键段，不存全量日志或镜像。
