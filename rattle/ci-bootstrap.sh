#!/usr/bin/env bash
# Mirrors bootstrap.sh at the revision pinned in rattle.yml. Each completed
# stage has a marker so a fresh runner can resume a timed-out build.
set -euo pipefail
cd "$(dirname "$0")/toolchain/rattle"
source bootstrap/steps.sh
export ANTT_CACHE_DIR=$PWD/build/stage1/antt-cache
mkdir -p build/stage{1..5}

for stage in {0..5}; do
    if [[ -f build/done-$stage ]]; then
        echo "Restored stage $stage"
        continue
    fi
    echo "Starting stage $stage at $(date -u)"
    case $stage in
        0)
            build_antt
            generate_sources
            bootstrap/mounts/generate.sh
            ;;
        1)
            compile_with_antt build/stage1/bootstrap
            ;;
        2)
            compile_with_prover build/stage1/bootstrap build/stage2
            build_image
            link build/stage1/bootstrap build/stage2 rattle --image "$image"
            ;;
        3)
            optimize build/stage2/rattle build/stage3
            link build/stage2/rattle build/stage3 rattle --image "$image"
            ;;
        4|5)
            previous=build/stage$((stage - 1))/rattle
            optimize "$previous" "build/stage$stage" -O3 --profile compiler/cli/rattle/profile.txt
            link "$previous" "build/stage$stage" rattle --image "$image"
            ;;
    esac
    touch "build/done-$stage"
done
diff --recursive --brief build/stage4 build/stage5
install build/stage5/rattle build/rattle
sha256sum build/rattle
