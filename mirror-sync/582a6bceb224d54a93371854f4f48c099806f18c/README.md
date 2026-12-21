# CNB 镜像同步防覆盖回归

日期：2026-12-21（北京时间）。主仓 [582a6bceb224d54a93371854f4f48c099806f18c](https://github.com/KSL-SERVER/MeridianOS/commit/582a6bceb224d54a93371854f4f48c099806f18c)。仅修改同步工作流，不涉及操作系统镜像。

环境：开发容器 Linux x86-64、Git 2.56.1、Python 3.12.16。对暂存提交中的工作流文件核对 Git blob 后执行 `python3 test_mirror.py sync-to-cnb.yml`，直接抽取 YAML 的实际运行脚本，不执行真实工作流、不访问生产镜像。YAML 解析、Shell 语法和 9 个隔离 Git 用例均通过：首次创建、已一致、快进、分叉、镜像领先、探测失败、拉取失败、并发创建导致普通推送被拒以及缺 Secret。

[测试日志](test.log) · [复现脚本](test_mirror.py)。本记录不声称验证了真实 CNB 凭据或公网故障。非图形配置测试，无适用的 QEMU 或截图；未改日常构建、release 或 tag。
