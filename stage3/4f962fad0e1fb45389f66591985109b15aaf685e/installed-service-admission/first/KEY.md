# 关键记录

以下重复项各保留一例；全量记录的摘要和各轮失败见 [RUNS.md](RUNS.md)。

## 启动记录及账本

```text
ELF_PLAN bytes=8377 entry=0x8000001000 loads=2 pages=3 R=814 RX=4281
INIT_ARGV_PASS cases=123 argc=16 bytes=290
INIT_HOST_PASS cases=461 calls=22169 spawn=901 ready=892 stop=886 reaped=889 retry=9 timeout_ticks=896
EXHAUST principal=1 map=1 stack=4 no_publication=6 all_resources_reclaimed=6
ROLLBACK prepublish denied=331 all=331 stacks=0 maps=0 IPC=16
FIRST_HOST_ONLY layout=A reserved=332 released=332 turns=8 checks=34 exit=257/73 reaped=1 entries=3
CAPACITY active=8 task_stacks=32 user_frames=97 principals=16 endpoints=16 fifo=128 overflow_denied=5
CAPACITY reclaim=8 stack_pages=0 leaked_frames=0 repeat_denied=7
DENIED storage=1 source=0 lost=0 issued=0 reserved=0
DENIED storage=0 source=1 lost=0 issued=0 reserved=0
DENIED storage=1 source=1 lost=1 issued=0 reserved=0
WAIT WAKE polls=2 deferred=1 transfer=3
WAIT TIMEOUT polls=2 deferred=1 transfer=0
WAIT CANCEL polls=2 deferred=1 transfer=0
WAIT CHANGED polls=0 deferred=1 transfer=0
WAIT ROOT polls=0 deferred=1 transfer=0
PROFILE cycles=64 principals=16 endpoints=8 depth=8 no_leak=1
PROFILE cycles=64 principals=16 endpoints=16 depth=8 no_leak=1
DENIED storage=0 source=0 lost=0 issued=0 reserved=0
POST A same b4cdc3348856330241685e4dc8acb5c5e6f93d1b0716066aed36887d4f30b47f
POST B same 7be557f4bfa19cc7975ad22897644383bfee9b60d2befb75f23eeb7fcfc97e06
PASS guest=0 harness_launch=80 matched_program_sets=80 matrix=4x331 resource_rollback=4x6 wait=4x5
PASS init_model=2x461 index_cases=2x123 repeated_role_builds=5 kernel_base_identical=1
```

## 隔离

数字的第一位为 NATIVE_GATE，第二位为 SERVICE_TASKS，均开 PROCESS_TASKS 和 NATIVE_CONTEXT。default 不开进程档。noext4 在 11 基础上关 EXT4_PROBE。back00 复用同一构建目录回切 00，PE 与之前一致。ordinary 是普通对象是否含部署首任务符号，installed 和 loan 分别是部署入口和借用是否连接。

```text
PASS default ordinary=0 installed=0 loan=0 pe=556032 sha256=0fb6af394a7951ecfee3348af907cc20277bce82b4ac08b935e9d87bd1b66160
PASS 00 ordinary=0 installed=0 loan=0 pe=559104 sha256=3317d9a9b28be65c5f9f5439b60f176b4b7028a23c37b0a6941315f7eff4329f
PASS 01 ordinary=0 installed=0 loan=0 pe=562176 sha256=0d7904d1fbb9725b3c9f03b666650271f513e78ff59d827996e4e717df6f7eec
PASS 10 ordinary=0 installed=0 loan=0 pe=561152 sha256=b8bafe3e6eeebd1c0133c4e0aefd089f7e09e68dc1d1b5b7d4fde7997a2ae2af
PASS 11 ordinary=0 installed=1 loan=1 pe=590336 sha256=267823c2d7ce6baed805d8429a2213c6d4d45bd3d40cbadd89af3edcd0480afd
PASS noext4 ordinary=0 installed=0 loan=0 pe=462848 sha256=fc6ba8e03942c85f185db3093531ef9b2090b3d5ed07549f5a84897976f2b85f
PASS back00 ordinary=0 installed=0 loan=0 pe=559104 sha256=3317d9a9b28be65c5f9f5439b60f176b4b7028a23c37b0a6941315f7eff4329f
```

## 失败与复测

```text
LeakSanitizer has encountered a fatal error.
LeakSanitizer does not work under ptrace
FileNotFoundError: [Errno 2] No such file or directory: 'mke2fs'
error: conflicting types for 'idle'
error: implicit declaration of function 'os_installed_stop_v1'
undefined reference to 'meridian_memcmp_v1'
Makefile:45: *** REPRODUCIBLE=1 requires BUILD=build.  Stop.
```

LSan 未运行；其他问题的宿主依赖、工具链及构建位置订正后均已复测。首轮普通对象缺件的符号检查不作证据，补建后另核对四档及附加配置。
