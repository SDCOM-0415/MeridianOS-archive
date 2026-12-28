#!/bin/bash
set -eu
n=$1
cc=$2
flavor=$3
query=$4
opts=()
case "$n" in baseline) opts+=(-DOLD);; esac
case "$cc" in gcc) opts+=(-O2 -fsanitize=undefined -fno-sanitize-recover=all);; clang) opts+=(-Oz);; *) exit 2;; esac
case "$flavor" in
 stream) ;;
 command) opts+=(-DMRD_INSTALLED_COMMAND=1);;
 output) opts+=(-DMRD_INSTALLED_COMMAND=1 -DMRD_INSTALLED_OUTPUT=1 src/user/shell/output.c);;
 ipc) opts+=(-DMRD_INSTALLED_COMMAND=1 -DMRD_INSTALLED_OUTPUT=1 -DMRD_INSTALLED_COMMAND_IPC=1 src/user/shell/output.c);;
 *) exit 2;;
esac
case "$query" in
 none) ;;
 host) opts+=(-DMRD_INSTALLED_HOSTNAME=1);;
 time) opts+=(-DMRD_INSTALLED_MONOTONIC=1);;
 both) opts+=(-DMRD_INSTALLED_HOSTNAME=1 -DMRD_INSTALLED_MONOTONIC=1);;
 *) exit 2;;
esac
bin=../host-$n-$cc-$flavor-$query
printf '%s %s %s %s: ' "$n" "$cc" "$flavor" "$query"
"$cc" -std=c17 -Wall -Wextra -Werror -no-pie -Isdk/include -Isrc/user/shell -Ibuild/sdk-lines \
     ../mrdsh-status.c src/user/shell/program.c src/user/shell/loop.c \
     sdk/src/{bytes,decimal,start_data,start_pack}.c build/native-mrdsh/parse.o \
     build/sdk-lines/out/arguments.o "${opts[@]}" -o "$bin"
"$bin"
