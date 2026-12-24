# FAT32 只读长名入口：审阅树整合核对

实际独立来宾源 `1a29a0d903aca5dc4604abe851acc11aa2a70a76` / 树 `856547897f873e710e561e5383fdc50f440676fd`，其 4/4 同次测试见 README（包含关闭的两种固件）。审阅本地 `037484abd5cf91640b92230d921c889893419645` / 树 `9df76d4d9e08a5ad8724043dde927fee9200f9a4`，远端 `c4a8cec8f36f21b85997d29c0f22239ed500a4d8` 同树。日期 2026-12-24 UTC。

审阅树从干净目录执行 `make tools`、`make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 FAT32_DIR_DIAG=1 all check iso usb` 通过，Live 1,029,120 B，余 2,560 B。宿主为 Debian 13.7，固定工具 f3a1cfb，完整构建日志 SHA-256 `33da2a0490d06fcc4dd80b712bb8c662f6fc8fa75be11e0295a17b2b384caa87`。

与独立真实来宾使用的已开启镜像对照，普通 PE、Live PE、整张 Legacy BIOS 镜像分别逐字节相同。Raw ISO 26 B 不同；固定 xorriso 只读提取的全部 5 件实际文件分别 byte identical（含 EFI、BIOS CD、引导目录、FAT16 ESP、普通 Legacy 镜像），不是全 ISO 同 SHA，也不声称在审阅树重新运行默认或 USB。独立来宾通过属于实际独立候选且代码载荷精确相同。

此入口只列显式临时 FAT32 资料卷直接文件名，不写盘/挂载/改变旧短名查找；此补充仅文本、摘录与 SHA-256，无新图。
