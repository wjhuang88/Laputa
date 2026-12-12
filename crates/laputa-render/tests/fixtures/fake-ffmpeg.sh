#!/bin/sh
# Versioned executable: never write or chmod this fixture during a test.
set -eu
arguments=$*
input=
while [ "$#" -gt 0 ]; do
    case "$1" in
        -i)
            shift
            input=$1
            break
            ;;
    esac
    shift
done
[ -n "$input" ]
printf '%s\n' "$arguments" > "${input%/*}/ffmpeg.log"
printf '\001\002\003\004\005\006\007\010\011\012\013\014\015\016\017\020'
