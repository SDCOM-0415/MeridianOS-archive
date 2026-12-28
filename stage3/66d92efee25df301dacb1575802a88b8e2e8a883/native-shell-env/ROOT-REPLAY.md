# 根代理独立重跑（宿主）

主仓 66d92efee25df301dacb1575802a88b8e2e8a883；2026-12-28，隔离 Linux 容器。按 REPORT.md 的前台矩阵、host.sh 和 compare.py，独立构建候选后复跑两编译器并比较基准产物。六件默认/独立 ELF 逐字节一致，十二件显式 ELF 均在原布局内，宿主用例结果一致。未运行来宾。

- 候选构建日志 SHA256: 590fde4b1db934cdfa66ff40ef9f50a8b4cde8452aa04d7e424ef479556f745b
- 两次候选宿主日志 SHA256 (一致): d1f1af585721f96c46858ec1bb39f4d8cf32304309a987e64c07f47bad568660
- ELF 对照日志 SHA256: 37d9d4e4604cfbd0c503568ad905dd43a0c549023e67324b1cc7d4233d9cea45
