# syntax=docker/dockerfile:1
# check=skip=InvalidDefaultArgInFrom
#
# Basalt, pinned, for sm_120 on CUDA 13.4.3. Built by ./build with the build context vendor/basalt
# (checked out detached at BASALT_SHA; Dockerfile.dockerignore beside this file keeps .git and
# build output out) and a second, named context `patches` (our patches/ directory). Every ARG below is passed by ./build from versions.env — the defaults are
# deliberately empty so a bare `docker build` fails instead of building something unpinned. That is
# exactly what InvalidDefaultArgInFrom warns about, hence the skip above.
#
# Layout: the binary takes the directory above its own bin/ as its install root (since 0.3.2; the
# compiled-in source path is gone). `basalt serve` runs `python -m serve.server` with
# <root>/.venv/bin/python, after checking that venv against <root>/uv.lock (serve/doctor.py, since
# 0.8.0); the expert profiles are <root>/data/profiles/; serve/ imports tools/model_file.py through
# sys.path (serve/engine/modelfile.py). So the build runs in /opt/basalt and the runtime stage puts
# bin/, serve/, tools/, data/, .venv/, pyproject.toml and uv.lock back at /opt/basalt — the same tree
# upstream's own Dockerfile ships. That file sits in the build context since 0.3.3 and is not used:
# -f names this one.
# (context/plans/completed/01_flashnext_container.md § Why a source-built two-stage image.)

ARG CUDA_DEVEL_IMAGE=
ARG CUDA_RUNTIME_IMAGE=

FROM ${CUDA_DEVEL_IMAGE} AS build

ARG DEBIAN_FRONTEND=noninteractive
# Ubuntu 24.04 candidates on 2026-11-04: cmake 3.28.3 (>= 3.24), g++ 13.2.0 (>= 13), ninja 1.11.1.
# ca-certificates and python3 are for the server's venv, which the build makes since 0.8.0 (below).
RUN apt-get update \
    && apt-get install --yes --no-install-recommends \
        ca-certificates \
        cmake \
        g++ \
        ninja-build \
        patch \
        python3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /opt/basalt
COPY . .

# Our local patches (../../patches/*.patch, Plan 12), applied in name order from the named build
# context `patches` that ./build passes. --fuzz=0: a patch that no longer fits the pin fails the build
# here instead of landing somewhere near. vendor/basalt itself is never edited.
RUN --mount=type=bind,from=patches,target=/patches \
    set -e; for p in /patches/*.patch; do \
        [ -e "$p" ] || continue; \
        echo "== applying ${p##*/}"; \
        patch -p1 --fuzz=0 --no-backup-if-mismatch < "$p"; \
    done

# CMAKE_CUDA_ARCHITECTURES is left to upstream's default (120): the only arch Basalt tests. The CPU
# ISA rungs (AVX2 / AVX-VNNI / AVX-512) are compiled per file and picked at run time, so no -march.
# BASALT_MODELS=all: every model upstream ships but the ones it calls deprecated (Qwen3.6-35B-A3B from v0.12.0). The word
# was the default through v0.5.7, required from v0.6.0, and the default again from v0.8.0. A list
# of the served models ("qwen4exp;hy4flash;inkling2") would build less; that is an owner decision.
#
# The build also makes /opt/basalt/.venv (cmake/python_env.cmake, 0.8.0; requirements.txt is gone): the
# configure downloads the uv release that file pins, checked against its SHA-256, and `uv sync --locked`
# installs the versions and hashes of uv.lock. The three UV_PYTHON words are upstream's Dockerfile's: the
# venv must run on /usr/bin/python3, which the runtime stage has at the same path, never on a Python uv
# would download into this stage. Bytecode is compiled here because the runtime writes none
# (PYTHONDONTWRITEBYTECODE).
ARG JOBS=16
ENV UV_PYTHON=/usr/bin/python3 \
    UV_PYTHON_PREFERENCE=only-system \
    UV_PYTHON_DOWNLOADS=never \
    UV_COMPILE_BYTECODE=1
RUN cmake -S /opt/basalt -B /opt/basalt/build -G Ninja \
        -DCMAKE_BUILD_TYPE=Release \
        -DBUILD_TESTING=OFF \
        -DBASALT_MODELS=all \
    && cmake --build /opt/basalt/build --parallel "${JOBS}" \
    && ls -l /opt/basalt/bin

FROM ${CUDA_RUNTIME_IMAGE}

ARG DEBIAN_FRONTEND=noninteractive
# Ubuntu 24.04 candidate on 2026-11-04: python3 3.12.3 (>= 3.12 since 0.8.0); the venv's python points
# at it. cuBLAS is the base's: the engine loads it on first use and links no CUDA library (0.8.0).
# FFmpeg 6.x runtime libs for Basalt's video input (Plan 22). Basalt dlopens these four at
# boot — src/vision/ffmpeg_api.cpp, the release-6 ABI row in include/basalt/vision/ffmpeg_abi.hpp
# — and needs all four from one release. noble's ffmpeg is 6.1.1, sonames .60/.60/.58/.7. The
# ldconfig check fails the build if any is missing, so the image cannot ship video-less silently.
# A Basalt pin bump can move the ABI row: re-read ffmpeg_abi.hpp before editing these four.
RUN apt-get update \
    && apt-get install --yes --no-install-recommends \
        ca-certificates \
        python3 \
        libavformat60 \
        libavcodec60 \
        libavutil58 \
        libswscale7 \
    && rm -rf /var/lib/apt/lists/* \
    && ldconfig \
    && ldconfig -p > /tmp/ldconfig.txt \
    && grep -qF 'libavformat.so.60 ' /tmp/ldconfig.txt \
    && grep -qF 'libavcodec.so.60 ' /tmp/ldconfig.txt \
    && grep -qF 'libavutil.so.58 ' /tmp/ldconfig.txt \
    && grep -qF 'libswscale.so.7 ' /tmp/ldconfig.txt \
    && rm -f /tmp/ldconfig.txt

COPY --from=build /opt/basalt/bin /opt/basalt/bin
COPY --from=build /opt/basalt/serve /opt/basalt/serve
COPY --from=build /opt/basalt/tools /opt/basalt/tools
COPY --from=build /opt/basalt/data /opt/basalt/data
COPY --from=build /opt/basalt/pyproject.toml /opt/basalt/uv.lock /opt/basalt/LICENSE /opt/basalt/THIRD_PARTY_LICENSES /opt/basalt/

# The server's venv as the build stage made it from uv.lock. The second line is the check `basalt serve`
# makes before it starts (serve/doctor.py): a package missing or at another version fails the build here.
COPY --from=build /opt/basalt/.venv /opt/basalt/.venv
RUN cd /opt/basalt && .venv/bin/python -B -c 'import sys; from serve.doctor import environment_problems; p = environment_problems(); print("\n".join(p) or "== .venv holds what uv.lock pins"); sys.exit(bool(p))'

ARG BASALT_REPO=
ARG BASALT_SHA=
ARG CUDA_VERSION_TAG=
# "<file>:<sha256, 12 hex>" per applied patch, or "none" (./build computes it).
ARG BASALT_PATCHES=
# A global ARG reaches only FROM lines; redeclared (no default) to inherit its value here.
ARG CUDA_RUNTIME_IMAGE
LABEL ai.basalt.ref="${BASALT_SHA}" \
      ai.basalt.repo="${BASALT_REPO}" \
      ai.basalt.patches="${BASALT_PATCHES}" \
      ai.basalt.cuda="${CUDA_VERSION_TAG}" \
      ai.basalt.base="${CUDA_RUNTIME_IMAGE}" \
      ai.basalt.arch="sm_120"

ENV PYTHONDONTWRITEBYTECODE=1
WORKDIR /opt/basalt
EXPOSE 8700
STOPSIGNAL SIGTERM
# Last, so nothing above runs as it. 1000 is `ubuntu` in the Ubuntu 24.04 base; ./run-qwen3.8-flash-next passes
# HOME=/home/ubuntu (Basalt's cache folder is ~/.cache/basalt/).
USER 1000:1000
ENTRYPOINT ["/opt/basalt/bin/basalt"]
CMD ["--help"]
