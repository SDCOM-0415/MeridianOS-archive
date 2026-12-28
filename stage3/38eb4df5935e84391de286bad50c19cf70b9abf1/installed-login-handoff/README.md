# 已安装 ROOT 到 logind 的交接文档复核

2026-12-28（UTC+8），隔离 Linux 宿主；主仓 `38eb4df5935e84391de286bad50c19cf70b9abf1`（基准 `4a9352d1b25eda7367797e2b2f4569b5185799e3`，树 `596d97acdab9bf91ff2213e4e6e86554be5330a5`）。

执行 `git diff --check`，以 Python Path 解析新增段落中的五个相对文件链接并逐个检查 is_file，核对新标题唯一、原会话小节保留，仅 docs/installed-system.md 增加 9 行。成功。

对照 main.c 的预检查→可选终端准备→登记授权→发布根视图，以及 reader.c 与内核启动前 eligibility。固定 logind 的当前入口仍用 None，READY 需真实后端；没有变更或接入驱动、凭据、批准与期限。纯文档，无镜像、来宾或截图。不勾路线图。
