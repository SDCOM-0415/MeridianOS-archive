/* Reuse the pinned host Shell doubles, TTY and byte input harness. */
#define main shell_smoke_main
#include "tests/shell.c"
#undef main
#include <stdio.h>

static const char *const commands[] = {
    "help", "version", "clear", "uptime", "date", "uname", "whoami", "hostname",
    "env", "history", "ps", "free", "mem", "pci", "ticks", "threads", "sched",
    "disk", "reboot", "shutdown", "fault", "ls", "cd", "pwd", "cat", "write",
    "mkdir", "rm", "cp", "mv", "touch", "edit", "df", "lang", "install", "tty",
    "echo", "raw"
};
static const struct translation {
    const char *code, *use, *arg, *desc, *unknown, *mkdir_info;
    const char *groups[8];
} locales[] = {
    {"en","Usage: ","Arguments: ","Description: ","Unknown command. Type help.","Create a directory.",
     {"help - commands", "System:", "Resources:", "Power:", "Files:", "Language:", "Install:", "Terminal:"}},
    {"zh-CN","用法: ","参数: ","说明: ","未知命令。请输入 help。","创建目录。",
     {"help - 命令列表", "系统:", "资源:", "电源:", "文件:", "语言:", "安装:", "终端:"}},
    {"zh-TW","用法: ","參數: ","說明: ","未知指令。請輸入 help。","建立目錄。",
     {"help - 指令清單", "系統:", "資源:", "電源:", "檔案:", "語言:", "安裝:", "終端:"}}
};
static const char *const lines[] = {
    "", " version clear uptime date uname whoami hostname env history",
    " ps free mem pci ticks threads sched disk"," reboot shutdown fault",
    " ls cd pwd cat write mkdir rm cp mv touch edit df", " lang [en|zh-CN|zh-TW]",
    " install [vd0 uefi|legacy] (Live media)", " tty echo raw"
};
int main(void) {
    struct session a = {0}, b = {0};
    os_shell_modules_init_v1();
    init(&a, 0); init(&b, 1);
    send(a, "write note.txt unchanged\n");
    for (size_t i = 0; i < sizeof locales / sizeof locales[0]; ++i) {
        const struct translation *lang = &locales[i];
        char buf[256], expected[256];
        snprintf(buf, sizeof buf, "lang %s\n", lang->code);
        input(&a, buf, strlen(buf));
        send(b, "  help   \n");
        const char *q = b.output;
        for (size_t j=0; j<8; ++j) {
            snprintf(expected,sizeof expected,"%s%s\n",lang->groups[j],lines[j]);
            q = strstr(q, expected);
            assert(q);
        }
        assert(strstr(q, "Ctrl+C") && strstr(q, "Ctrl+U"));
        for (size_t j = 0; j < sizeof commands / sizeof commands[0]; ++j) {
            const char *cmd = commands[j];
            snprintf(buf, sizeof buf, "help %s\n", cmd);
            input(&a, buf, strlen(buf));
            snprintf(expected, sizeof expected, "%s%s", lang->use, cmd);
            const char *usage = strstr(a.output, expected);
            assert(usage && !strstr(a.output, lang->unknown));
            const char *args = strstr(usage, lang->arg);
            assert(args && args[strlen(lang->arg)] != '\n');
            const char *desc = strstr(args, lang->desc);
            assert(desc && desc[strlen(lang->desc)] != '\n');
            assert(strstr(desc, "\nTTY1 OS> "));
            assert(!a.shell.install_mode && !a.shell.raw && disk_calls == 0);
            assert(!strcmp(os_shell_language_v1(),lang->code));
            printf("[%s] %s",lang->code,a.output);
            putchar('\n');
        }
        send(a,"    help    mkdir    \n");
        assert(strstr(a.output,lang->mkdir_info));
        send(a,"help mkdi\n");
        assert(strstr(a.output,lang->unknown) && strstr(a.output,"help mkdir?"));
        send(a,"help no-such-command\n");
        assert(strstr(a.output,lang->unknown));
        send(a,"help mkdir extra\n");
        assert(strstr(a.output,lang->use) && !strstr(a.output,lang->unknown));
        send(a,"helprm\n");
        assert(strstr(a.output,lang->unknown));
        send(a,"help install vd0 legacy\n");
        assert(!a.shell.install_mode && strstr(a.output,lang->use));
        send(a,"cat note.txt\n");
        assert(strstr(a.output,"unchanged\nTTY1 OS> "));
        send(a,"tty\n");
        assert(strstr(a.output, "canonical echo=on intr=on"));
        send(a, "help fault\0junk\n");
        assert(!strstr(a.output,lang->use));
        puts("PASS: grouped list, 38 topics, current locale, whitespace, unknown, prefix, extra arguments, no effects");
    }
}
