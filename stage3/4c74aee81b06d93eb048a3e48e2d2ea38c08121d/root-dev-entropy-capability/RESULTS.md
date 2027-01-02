# 根卷独立开发验证档：双固件 RDSEED 能力检查

2027-01-02（UTC+8），对设计提交 `4c74aee81b06d93eb048a3e48e2d2ea38c08121d` 的验证前置做独立检查。QEMU 10.0.13，x86-64 q35 TCG，单核 256 MiB，无网卡，独占窗口。仅载入只读探针软盘或 FAT 启动文件，启动前后 SHA-256 相等；OVMF 变量盘是一次性可写副本。**未启动 Meridian OS、未使用系统盘或认证，未验根卷首读、服务或登录。** 只输出能力与指令是否成功，不读取或记录输出值。

| 固件 | -cpu max | -cpu max,-rdseed |
| --- | --- | --- |
| SeaBIOS | CPUID bit 存在，指令成功 | CPUID bit 不存在，未执行指令 |
| OVMF | CPUID bit 存在，指令成功 | CPUID bit 不存在，未执行指令 |

四组均通过，debug-exit 33。不表示该源已经通过生产随机池初始化、复检或登录验收。可以继续使用既有 RDSEED/HMAC-DRBG 路径，不需要另写开发随机源。首次 NASM 试编将绝对字宽重定位当作错误，未启动来宾；改用段内常量偏移后编译通过。测试为无显示探针，未截屏。

## 命令与源程序

```sh
nasm -f bin -Wall -Werror boot.asm -o boot.raw
truncate -s 1474560 boot.raw
clang --target=x86_64-pc-windows-msvc -ffreestanding -fno-stack-protector -Oz -Wall -Wextra -Werror -c boot_efi.c -o boot_efi.obj
lld-link /entry:efi_main /subsystem:efi_application /nodefaultlib /timestamp:0 /out:BOOTX64.EFI boot_efi.obj
truncate -s 64M efi.raw
mkfs.fat -F 32 efi.raw
mmd -i efi.raw ::/EFI ::/EFI/BOOT
mcopy -i efi.raw BOOTX64.EFI ::/EFI/BOOT/BOOTX64.EFI
chmod 400 boot.raw efi.raw
```

QEMU 共同参数：`-machine q35,accel=tcg -cpu max -smp 1 -m 256 -no-reboot -display none -serial none -monitor none -nic none -debugcon file:probe.log -device isa-debug-exit,iobase=0xf4,iosize=0x04`；负对照改 CPU 为 `max,-rdseed`。SeaBIOS 加 `-boot a -drive file=boot.raw,if=floppy,format=raw,readonly=on`。OVMF 加标准只读 `OVMF_CODE_4M.fd` 及一次性 `OVMF_VARS_4M.fd` 副本为 pflash，再加 `-drive file=efi.raw,if=none,format=raw,readonly=on,id=boot -device virtio-blk-pci,drive=boot,bootindex=0`。独占锁与 25 秒外部看门狗启用。

### boot.asm

```nasm
bits 16
org 0
jmp 0x7c0:(start-$$)
start:
    cli
    xor ax, ax
    mov ax, 0x7c0
    mov ds, ax
    xor ax, ax
    mov ss, ax
    mov sp, 0x7c00
    cld
    mov eax, 0
    cpuid
    cmp eax, 7
    jb no_cap
    mov eax, 7
    xor ecx, ecx
    cpuid
    bt ebx, 18
    jnc no_cap
    mov cx, 32
.retry:
    rdseed eax
    jc okay
    loop .retry
    mov si, (retry_limit-$$)
    jmp print
okay:
    mov si, (supported-$$)
    jmp print
no_cap:
    mov si, (unsupported-$$)
print:
    mov dx, 0xe9
.byte:
    lodsb
    test al, al
    jz done
    out dx, al
    jmp .byte
done:
    mov dx, 0xf4
    mov al, 0x10
    out dx, al
    hlt
    jmp $
supported db 'RDSEED: CPUID advertised and instruction succeeded', 10, 0
unsupported db 'RDSEED: CPUID not advertised', 10, 0
retry_limit db 'RDSEED: instruction reached retry limit', 10, 0
times 510-($-$$) db 0
dw 0xaa55
```

### boot_efi.c

```c
typedef unsigned int u32;
typedef unsigned char u8;

static void put(unsigned short port, u8 val) {
    __asm__ volatile("outb %0,%w1" : : "a"(val), "Nd"(port));
}
static void print(const char *s) {
    while (*s) put(0xe9, (u8)*s++);
}
int efi_main(void *image, void *system) {
    (void)image; (void)system;
    u32 a=0,b,c=0,d;
    __asm__ volatile("cpuid" : "+a"(a), "=b"(b), "+c"(c), "=d"(d));
    if (a < 7) goto no;
    a=7; c=0;
    __asm__ volatile("cpuid" : "+a"(a), "=b"(b), "+c"(c), "=d"(d));
    if (!(b & (1u<<18))) goto no;
    for (unsigned i=0;i<32;++i) {
        u8 ok;
        __asm__ volatile("rdseed %%rax; setc %0" : "=qm"(ok) : : "rax", "cc");
        if (ok) {
            print("RDSEED: CPUID advertised and instruction succeeded\n");
            goto done;
        }
    }
    print("RDSEED: instruction reached retry limit\n");
    goto done;
no:
    print("RDSEED: CPUID not advertised\n");
done:
    put(0xf4,0x10);
    return 0;
}
```

### 原始日志和输入摘要

```text
8a1769d060aded3024970e54b01f7bb4a2ce7318c46de7cad5260e8eb3c3646d  boot.asm
e6299d64810974f8b2027848198053edd83b0e2728e3de93ceed04f611321b3e  boot_efi.c
dc0a3f38a790d767e8fa40f538d808caab12ae9bb9cc9af82994f4010be57101  boot.raw
9dd89e264f3ef2a79e774858d2625c495ddc88251b725c20df11453a0a6c4d0d  efi.raw
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  build.log
f522bf46cc2cfa3bf6c540db3d8ef9b4bc325392ddd52adf477f54eaa13906e6  efi-build.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  qemu.err
ee8199453b5ae06238feb1ba6d8e0f10f93bce0595b8d874c9396526d605cb57  debug.log
ee8199453b5ae06238feb1ba6d8e0f10f93bce0595b8d874c9396526d605cb57  bios-on.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-on.err
ea88e787792030f8c8677718a289c52ea3d818d8ac9e727c31c26d8f40534758  bios-on.rc
daaf4a521debcaa96f544feef908ddfecf1bd20740e42e5c64d457317ad3ec98  bios-off.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-off.err
4c850fde3ba1d7fa2ae07b0e36ea260728e598844dcaf504e71b3051e1931d25  bios-off.rc
ee8199453b5ae06238feb1ba6d8e0f10f93bce0595b8d874c9396526d605cb57  uefi-on.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-on.err
4c91841afafcff54e0f17962adc3477b9f906fd30d63427bd06cd012f0940e23  uefi-on.rc
daaf4a521debcaa96f544feef908ddfecf1bd20740e42e5c64d457317ad3ec98  uefi-off.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-off.err
2fefa1a1391c98b7ae07f239dc15e9b2e28bd0f54b8f825fdd4a2f0e2e4549d3  uefi-off.rc
```
