/* Standalone host regression for the kernel's versioned RAMFS ABI.
 * Run against the pinned Rust toolchain, without linked std or panic glue:
 *   rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort \
 *     -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp src/kernel/ramfs.rs -o ramfs.o
 *   cc -std=c17 -Wall -Wextra -Werror -Iinclude tests/ramfs.c ramfs.o -o test-ramfs
 *   ./test-ramfs
 */
#include <os/ramfs.h>
#include <assert.h>
#include <stdio.h>
#include <string.h>

static char result[4096];
static size_t length;
static int guard;

static void capture(void *ctx, const char *bytes, size_t len) {
    assert(ctx == &length && len && len < sizeof result - length);
    if (guard) {
        guard = 0;
        assert(!os_ramfs_command_v1(0, "mkdir nested", 12, 1, capture, &length));
    }
    memcpy(result + length, bytes, len);
    length += len;
    result[length] = 0;
}

static const char *cmd_lang(unsigned tty, const char *line, unsigned lang) {
    length = 0;
    result[0] = 0;
    assert(os_ramfs_command_v1(tty, line, strlen(line), lang, capture, &length));
    return result;
}

static const char *cmd(unsigned tty, const char *line) {
    return cmd_lang(tty, line, 1);
}

static void expect(unsigned tty, const char *line, const char *expected) {
    const char *got = cmd(tty, line);
    if (strcmp(expected, got)) {
        fprintf(stderr, "%s: expected [%s], got [%s]\n", line, expected, got);
        assert(0);
    }
}

int main(void) {
    os_ramfs_open_v1(0);
    os_ramfs_open_v1(1);
    assert(!os_ramfs_editing_v1(0));
    assert(!os_ramfs_command_v1(0, NULL, 0, 1, capture, &length));
    assert(!os_ramfs_command_v1(0, "a", 1, 1, NULL, NULL));
    assert(!os_ramfs_command_v1(2, "df", 2, 1, capture, &length));
    assert(!os_ramfs_command_v1(0, "pwd\0z", 5, 1, capture, &length));
    assert(!os_ramfs_command_v1(0, "help", 4, 1, capture, &length));
    assert(!os_ramfs_command_v1(0, "", 0, 1, capture, &length));
    char longbuf[129];
    memset(longbuf, 'x', sizeof longbuf);
    assert(!os_ramfs_command_v1(0, longbuf, 128, 1, capture, &length));
    guard = 1;
    expect(0, "pwd", "/\n");
    assert(!guard);
    expect(0, "ls", "(empty)\n");
    assert(strstr(cmd_lang(0, "cat missing", 2), "路径"));
    assert(strstr(cmd_lang(0, "cat missing", 3), "路徑"));
    expect(0, "pwd /", "Invalid arguments. Type help.\n");
    expect(0, "  mkdir   /work/   ", "");
    expect(0, "mkdir /work", "Destination exists.\n");
    expect(0, "mkdir /work/d", "");
    expect(1, "cd /work//./d", "");
    expect(0, "pwd", "/\n");
    expect(1, "pwd", "/work/d\n");
    expect(0, "ls /work", "d/\n");
    expect(0, "rm /work/d", "In use.\n");
    expect(0, "rm /work", "Directory not empty.\n");
    expect(0, "mv /work /work/d/new", "Cannot move a directory into itself.\n");
    expect(0, "mv /work /w", "");
    expect(1, "pwd", "/w/d\n");
    expect(1, "cd ..", "");
    expect(1, "write note first  line", "");
    expect(1, "touch note", "");
    expect(0, "cat /w/note", "first  line\n");
    expect(1, "cp note d", "");
    expect(1, "cp note d", "Destination exists.\n");
    expect(1, "write note next", "");
    expect(1, "cat d/note", "first  line\n");
    expect(1, "write note", "Invalid arguments. Type help.\n");
    expect(1, "mv note d/file", "");
    expect(1, "cat note", "Path not found.\n");
    expect(1, "cat d/file", "next\n");
    expect(0, "cp /w/d /copy", "Expected a file.\n");
    expect(0, "cat /w/d", "Expected a file.\n");
    expect(0, "rm /", "Invalid path.\n");
    expect(0, "rm /w/d/..", "Invalid path.\n");
    expect(0, "mkdir a b", "Invalid arguments. Type help.\n");
    expect(0, "touch /w/d/note/", "Not a directory.\n");
    expect(0, "touch /w/missing/../a", "Path not found.\n");
    expect(0, "cd /w/d/note/..", "Not a directory.\n");
    expect(0, "cd ../../../", "");
    expect(0, "pwd", "/\n");
    expect(1, "cd d", "");
    assert(strstr(cmd(1, "edit note"), "first  line\nAppend"));
    assert(os_ramfs_editing_v1(1));
    expect(1, "extra", "");
    expect(1, "rm file", ""); /* inserted literally, not a command */
    expect(1, ":p", "first  line\nextra\nrm file\n");
    expect(1, ":d", "");
    expect(1, "::q", "");
    expect(1, "", "");
    expect(0, "cat /w/d/note", "first  line\n");
    expect(0, "rm /w/d/note", "In use.\n");
    expect(0, "write /w/d/note changed", "In use.\n");
    expect(0, "edit /w/d/note", "In use.\n");
    expect(0, "mv /w/d/note /new", "In use.\n");
    expect(1, ":wq", "Saved in RAM.\n");
    assert(!os_ramfs_editing_v1(1));
    expect(0, "cat /w/d/note", "first  line\nextra\n:q\n\n");
    cmd(1, "edit note");
    expect(1, ":clear", "");
    expect(1, ":p", "");
    expect(1, ":q", "Edit cancelled.\n");
    expect(1, "cat note", "first  line\nextra\n:q\n\n");
    cmd(1, "edit new");
    expect(0, "mkdir /w/d/new", "In use.\n");
    os_ramfs_cancel_v1(1);
    expect(1, "cat new", "Path not found.\n");
    cmd(1, "edit file");
    expect(1, ":clear", "");
    longbuf[127] = 0;
    for (int i = 0; i < 8; ++i) expect(1, longbuf, "");
    assert(strstr(cmd(1, "overflow"), "1024"));
    expect(1, ":wq", "Saved in RAM.\n");
    assert(strlen(cmd(1, "cat file")) == 1024);
    cmd(1, "edit file");
    os_ramfs_open_v1(1);
    assert(!os_ramfs_editing_v1(1));
    expect(1, "pwd", "/\n");
    expect(0, "rm /w/d/note", "");
    expect(0, "rm /w/d/file", "");
    expect(0, "rm /w/d", "");
    expect(0, "rm /w", "");
    expect(0, "touch 12345678901234567890123456789012", "Name exceeds 31 bytes.\n");
    expect(0, "touch 1234567890123456789012345678901", "");
    expect(0, "cat 1234567890123456789012345678901", "");
    expect(0, "rm 1234567890123456789012345678901", "");
    assert(strstr(cmd(0, "df"), "0/32"));
    /* Deepest possible directory tree, no recursion and no allocation. */
    for (int i = 0; i < 32; ++i) {
        expect(0, "mkdir x", "");
        expect(0, "cd x", "");
    }
    assert(strlen(cmd(0, "pwd")) == 65);
    expect(0, "touch y", "RAMFS full.\n");
    assert(strstr(cmd(0, "df"), "32/32"));
    cmd(1, "edit y");
    expect(1, "draft", "");
    expect(1, ":wq", "RAMFS full.\n");
    assert(os_ramfs_editing_v1(1));
    expect(0, "cd ..", "");
    expect(0, "rm x", "");
    expect(1, ":wq", "Saved in RAM.\n");
    expect(0, "cat /y", "draft\n");
    puts("RAMFS: success, isolation, paths, editor, limits, reentry and locale tests passed.");
}
