# 3A：SDK 与 ext4 快照文档核对

主仓 [`e78b42f682999bae6affd2552b1519eaba690cc1`](https://github.com/KSL-SERVER/MeridianOS/commit/e78b42f682999bae6affd2552b1519eaba690cc1)。基线 `786e4719c0d86dd9b9e195909fa83fb87cb93333`，本地同树父提交 `cc370b6f6f8ff5d26327761b6b0fe315193be331`（树 `04be2c8bed5a4b0d21ba279c51b0a70678f59e0c`）。实测候选树 `f0dde3bf44740dd28bb8903c0bf8a735b02c7e0b`。

2026-12-24 UTC 18:31–18:34，Debian 13 x86-64 独立容器，Git 2.56.1、Python 3.12.16。**仅文档，检查通过。** 两处均只改原段末句，不改路线图、目标产物、默认选项或实现。

- README.md:30 区分 `make sdk` / `make sdk-dist` 与另行交付的三语言模板。模板生成可重定位对象或静态归档，不能独立运行。对照 [SDK 静态链接](../856f2d977e885a9a4efc206dc24a61f3aaa383bd/sdk-lines-selective-static-link-20261224/README.md)。
- docs/design.md:404 区分原 1 KiB 快照与可选 8 KiB 普通资料快照。后者显式核对 PARTUUID 和 FS UUID，单次仍最多读 1 KiB，不选根。37,978 字节仅指受验 dev 样例。对照 [ext4 资料读取](../93b70fe89804e27bf6f189646c2413ac5c08acd4/ext4-public-data-vfs-20261224/README.md)和[暂存资料](../07725875d1072a864ebfc6e63cea8c4cf46efbd3/root-stage-check.md)。

先用 `git diff --check`、`git diff --cached --check` 确认无空白错误，`git write-tree` 冻结后用 `git diff --numstat HEAD f0dde3bf44740dd28bb8903c0bf8a735b02c7e0b` 核实每份仅 1+/1−。18:34:20 用仓外 `python3 -B -c` 读取 `git show <tree>:<path>`，逐行比较、检查 UTF-8、围栏、改动行的行内标记、仓内链接及标题锚点，核对 7 份源码和文档中 18 处边界。41 个标题未变，4 对围栏、93 处仓内链接（含 20 个锚点）通过，37 处外链未请求；[摘要与结论](sdk-ext4-docs.tsv)。

未渲染 GitHub 页面，未编译、运行客机或复测功能；不代表真实根卷切换、用户进程通信、首次登录或阶段 3A 通过。
