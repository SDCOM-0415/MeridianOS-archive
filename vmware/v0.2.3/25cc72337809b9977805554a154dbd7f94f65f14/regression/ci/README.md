# 先期独立 CI 记录

2026-12-28，主仓 25cc72337809b9977805554a154dbd7f94f65f14。范围明确前已触发的 [build.yml](https://github.com/KSL-SERVER/MeridianOS/actions/runs/52324278377)，在 GitHub Actions Ubuntu 24.04 用 Clang/LLD 18 运行 make tools、make -j2 all check、make smoke。5 个宿主测试程序及 23 项 Python 测试、QEMU TCG 双链通过。附 CI 产物的串口、内核和启动记录，14 张 QEMU PPM 截图无损转为 PNG。这些证据不计入 Windows VMware 的结果。
