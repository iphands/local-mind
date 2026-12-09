# OpenCode 2 (no oh-my-opencode, no ocmonitor) on top of ocli-base (Dockerfile.base)
# Built by ./bin/build-container-opencode
FROM ocli-base

## FAST UPGRADE PATH
RUN echo "bump_006 Opencode 2.4.6"
# v2 installs as ~/.opencode/bin/opencode (plus an opencode2 shim); --no-modify-path: ~/bin symlinks below
RUN curl -fsSL https://opencode.ai/v2/install | bash -s -- --no-modify-path

# ~/bin/opencode2 is the raw binary; bin/ holds ~/bin/opencode (joins the container's
# `opencode serve`) and ~/bin/opencode-serve (runs that serve). COPY'd, not symlinked, so
# neither may already exist as a symlink here
RUN ln -s /home/iphands/.opencode/bin/opencode /home/iphands/bin/opencode2

# oc-pair mints pairing links for this container's serve, but lives in the git-tracked
# local-mind tree (bind-mounted into the container at the same path -- see oc-pair's
# header). Symlink it into ~/bin so it is on PATH next to opencode/opencode-serve.
RUN ln -sf /home/iphands/prog/ai/local-mind/bin/oc-pair /home/iphands/bin/oc-pair

COPY --chown=iphands:iphands bin/ /home/iphands/bin/
RUN chmod 755 /home/iphands/bin/opencode /home/iphands/bin/opencode-serve

CMD [ "/bin/bash", "-l" ]
