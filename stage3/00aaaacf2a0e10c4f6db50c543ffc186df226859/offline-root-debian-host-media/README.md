# 3A-3：Debian 13 amd64 离线接收器宿主介质预检

2026-12-28（UTC+8）。主仓上下文 `00aaaacf2a0e10c4f6db50c543ffc186df226859`。仅核对公开发布元数据及本地临时空间，不下载、运行或验证任何操作系统镜像本体，无截图；没有新的正式接收器检查、根卷制备、来宾或登录验收。

1. Debian `trixie` 的 [Release](https://deb.debian.org/debian/dists/trixie/Release) 与 [Release.gpg](https://deb.debian.org/debian/dists/trixie/Release.gpg)，用 Debian 归档公钥环与 `sqv` 验证，3/3 签名有效。[固定安装器 SHA256SUMS](https://deb.debian.org/debian/dists/trixie/main/installer-amd64/20250803+deb13u8/images/SHA256SUMS) 下载的是 80,699 字节文本，命中签署 Release 中的 SHA-256 `cf5f674acf58a239e6273527cf61aa863e31e5444b048ae6a9ba3dc69a15c4c1`。该文件只说明 `./netboot/mini.iso` **预期** SHA-256 为 `d69ef04351f88be12f06a226a5b798d561ad4fa317e4ec74f4cce6a621ff9b1e`；仅用 HEAD 核对固定 URL 返回 200、67,108,864 字节，未取得镜像内容。不要把 URL 返回、摘要清单或签名验证等同镜像本体已验证。
2. [Debian 联网安装](https://www.debian.org/distrib/netinst) 要有官方软件源连通性及独立目标盘。[官方最小安装估算](https://www.debian.org/releases/trixie/amd64/apds02.en.html) 为 647 MB；[无桌面建议](https://www.debian.org/releases/trixie/amd64/ch03s04.en.html) 为 4 GB。测试环境约 683 MiB 可用，扣除 64 MiB 介质和 200 MiB 安全余量，只剩约 419 MiB，尚未计入安装临时数据和文件系统开销，故没有下载或启动。当前 [Debian 官方云镜像](https://cloud.debian.org/images/cloud/)仅公布 TLS/校验和，不符合本批所需的独立签名要求，未取用。
3. 有合适的 Debian 13 amd64 受控环境后，用正常发行版工具正规安装 `coreutils`、`e2fsprogs`、`libarchive13t64` 及依赖，随后在断网的非特权会话中复验固定五项以及 `mke2fs -d -`。既有容器 0/5 结果及独立部署核准前提仍不变。工具前提具备后也不能直接推断真实根切换、服务就绪或登录结果。

最低复现命令（不拉取镜像内容）：

```sh
set -eu
b=https://deb.debian.org/debian/dists/trixie
p=main/installer-amd64/20250803+deb13u8/images/SHA256SUMS
curl --proto '=https' -fsS "$b/Release" -o Release
curl --proto '=https' -fsS "$b/Release.gpg" -o Release.gpg
sqv --keyring /usr/share/keyrings/debian-archive-keyring.gpg --signatures 3 Release.gpg Release
curl --proto '=https' -fsS "$b/$p" -o SHA256SUMS
wc -c SHA256SUMS
sha256sum SHA256SUMS
grep -F "$p" Release
grep -F '  ./netboot/mini.iso' SHA256SUMS
curl --proto '=https' -fsSI "$b/${p%/*}/netboot/mini.iso"
```

先验证签名，再将实际 SHA-256 和字节数与 `Release` 的 `SHA256` 节比对；同路径的 MD5 行不能代替 SHA-256。本次完整验证日志 SHA-256：`efdf36e8eb9d82fe56ca25fbdd1724add191baed7b86c0530c3cc7c6bad33296`，原日志不入仓。
