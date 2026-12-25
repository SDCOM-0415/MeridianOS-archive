# 3A-4 / S3-TIME-4：本地民用时间反查 UTC

2026-12-25 UTC；源码树 `b6ae9b9ab65d75397d112020527192a5ffcd9999`，本地测试提交 `6d2b3150f98f3fe4e554a5a211c5e357fe04c44d`，公开同树提交见归档目录。只为默认关闭的 `TIME_ZONES=1` 增加可信内核纯值调用 `os_time_zone_resolve_v1`。C 输入 28 B、返回 24 B。显式选择既有 13 个地区之一并传入 24 小时制公历及纳秒；普通本地时间有一个 UTC 值，回拨重叠有两个按 UTC 排序的值，不代选。跳空、超出 UTC 的 2000–2099 年窗口和无效输入分别报告；无效结果 `count=0` 且时间值清零。放大到各地本地日期时允许合法的 1999/2100 边缘，不把不存在的墙上时间与窗口之外混同。拒绝闰秒。本批不读写系统时钟、RTC 或配置、不添加 Shell 命令。

## 独立宿主对照

Debian x86-64、固定 Rust 1.85.1、GCC 14.2。原 IANA 2026f 压缩包 SHA-256 `01b4a91cec5167ed48c11e8ab78f2048cead78ce94b0cafcad0ae8c5a3044d3d`；不更新规则、不依赖宿主系统时区数据库。用本机 `zic -d inputs/zoneinfo` 独立编译已固定的 asia、australasia、europe、northamerica、etcetera；用 Python ZoneInfo 两个 fold 都回转到同本地公历才算有效，先得到独立 UTC 候选，再过滤窗口。Rust 按 `rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=z` 构建时区对象（公历对象用 opt-level=2，均关矢量化），链接宿主共享对象；`python3 -B harness/compare.py host`。仓外与发布目录不含生成库、向量或完整日志。

- 561,511 个反向判据：479,090 单值、41,100 跳空、41,100 双值、78 窗口外、143 非法；覆盖逐日、所有 1,400 个时区跳变的本地缺段/重叠每分钟、边界 ±1ns、Lord Howe 半小时和非整点偏移、窗口两端及非法公历。常规正向回归 496,925 对（含所有 1,400 转换）、44,200 个公历字段对照和 247 无效输入。
- 另用 C17 直接包含产品头，链接相同 Rust 对象，`TZDIR=inputs/zoneinfo temp/hourly` 逐个对照 11,395,800 个 UTC 整点（13 地区×100 年）；正向核 glibc localtime_r，逆向在该本地日期加 999,999,999 ns 后应包含原 UTC 值，若有两值则必须严格递增，无重复。

## 产品构建

固定档案工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，单任务 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 <配置> all check iso usb`。干净检出三套通过（每套 5 个 C 测试及 23 个 Python），保留新符号于启用组合的安装 PE、Live PE map；不抬容量限制：

| 配置 | BIOS Live B | 余量 B |
|---|---:|---:|
| TIME_ZONES=1 | 1,029,120 | 2,560 |
| 默认 | 1,019,904 | 11,776 |
| RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1 | 1,031,680 | 0 |

反查是宿主实际执行、目标只完成构建/链接；没有本批 QEMU、真机、持久用户偏好或完整 tzdb。原版普通 date 和已存在的 UTC→本地接口不另作新主张。不能勾选 S3-TIME-4 或 3A。
