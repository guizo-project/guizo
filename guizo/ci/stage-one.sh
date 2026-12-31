#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Builds the compiler of this tree in one stage and without proofs, with the one that the site offers, and with it the
# programs that link for another system. rattle/bootstrap/steps.sh knows how. The compiler is then
# rattle/build/stage1/bootstrap, and each LINKER, a crate of rattle/compiler/cli, rattle/build/linkers/LINKER.
#
# ANTT is the checker, built from this tree by antt-build.sh: one source of the compiler is text that the checker prints.
#
# Usage: stage-one.sh TOOLCHAIN ANTT TIMES [LINKER...]
# TOOLCHAIN is the folder that stack-toolchain.sh prints. TIMES is a file that gets a line with the seconds of each step.
set -euo pipefail

usage="usage: stage-one.sh TOOLCHAIN ANTT TIMES [LINKER...]"
toolchain=$(realpath "${1:?$usage}")
antt=$(realpath "${2:?$usage}")
times=$(realpath "${3:?$usage}")
shift 3
cd "$(dirname "$0")/../../rattle"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export ANTT_CACHE_DIR=$work/antt-cache

# shellcheck source=/dev/null # It is upstream's.
source bootstrap/steps.sh

# written NAME BEGAN: writes down the seconds of a step.
written() { printf '%s\t%s\n' "$1" "$(($(date +%s) - $2))" | tee -a "$times"; }

began=$(date +%s)
install -D -m 755 "$antt" build/cargo/release/antt
generate_sources
written sources "$began"

began=$(date +%s)
rm -rf build/stage1 build/linkers
mkdir -p build/stage1 build/linkers
compile "$toolchain/bin/rattle" build/stage1 compiler/cli/bootstrap
link "$toolchain/bin/rattle" build/stage1 bootstrap
written compiler "$began"

for linker; do
  began=$(date +%s)
  mkdir "$work/$linker"
  compile "$PWD/build/stage1/bootstrap" "$work/$linker" "compiler/cli/$linker"
  link "$PWD/build/stage1/bootstrap" "$work/$linker" "$linker"
  mv "$work/$linker/$linker" "build/linkers/$linker"
  written "$linker" "$began"
done
