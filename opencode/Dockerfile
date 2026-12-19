# OpenCode 2 (no oh-my-opencode, no ocmonitor) on top of ocli-base (Dockerfile.base)
# Built by ./bin/build-container-opencode
FROM ocli-base

# Headless Blender + the Blender Lab MCP server (bin/blender-mcp-headless runs both; `blender`
# in opencode.jsonc). Above the fast path so an OpenCode bump does not reinstall it.
# No weak deps: they add over 1 GB. Both parts of the MCP project come from
# one pinned commit: mcp/ is the stdio server, addon/ the extension that listens inside Blender.
# In /opt because ~/.local and ~/.config are bind-mounted over at runtime.
ARG BLENDER_MCP_COMMIT=dbbf836ad4b1025f14a2b3b504c43903f39e0b04
RUN sudo dnf install -y --setopt=install_weak_deps=False blender
RUN sudo install -d -o iphands -g iphands /opt/blender-mcp && \
    git clone https://projects.blender.org/lab/blender_mcp.git /tmp/blender_mcp && \
    git -C /tmp/blender_mcp checkout --detach "${BLENDER_MCP_COMMIT}" && \
    python3.12 -m venv /opt/blender-mcp/venv && \
    /opt/blender-mcp/venv/bin/pip install --no-cache-dir /tmp/blender_mcp/mcp && \
    mkdir -p /opt/blender-mcp/extensions/system && \
    cp -r /tmp/blender_mcp/addon/blender_mcp_addon /opt/blender-mcp/extensions/system/mcp && \
    rm -rf /tmp/blender_mcp
COPY --chown=iphands:iphands bin/blender-mcp-headless /home/iphands/bin/
COPY scripts/blender-mcp-smoke.py /tmp/
# Renders and saves through the MCP server; fails the build if any part does not work
RUN /opt/blender-mcp/venv/bin/python /tmp/blender-mcp-smoke.py && sudo rm -rf /tmp/blender-mcp*

## FAST UPGRADE PATH
RUN echo "bump_006 Opencode 2.5.0"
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
RUN chmod 755 /home/iphands/bin/opencode /home/iphands/bin/opencode-serve /home/iphands/bin/blender-mcp-headless

CMD [ "/bin/bash", "-l" ]
