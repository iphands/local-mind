"""Smoke test for bin/blender-mcp-headless: run with /opt/blender-mcp/venv/bin/python.

The opencode Dockerfile runs it at build time, so a Blender or add-on that no longer works
fails the build. Also usable by hand inside the container. Drives the launcher the way OpenCode
does (stdio MCP): create an object, save a .blend, render a PNG on the CPU, reopen the .blend
with a *_for_cli tool, then check that no Blender is left behind.
"""

import asyncio
import pathlib
import subprocess
import sys
import tempfile

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

LAUNCHER = "/home/iphands/bin/blender-mcp-headless"

BUILD_SCENE = """
import bpy
bpy.ops.mesh.primitive_monkey_add(location=(0, 0, 2))
bpy.context.object.name = "Smoke"
scene = bpy.context.scene
scene.render.engine = "CYCLES"
scene.cycles.device = "CPU"
scene.cycles.samples = 1
scene.render.resolution_x = scene.render.resolution_y = 64
scene.render.resolution_percentage = 100
scene.render.filepath = {png!r}
bpy.ops.render.render(write_still=True)
bpy.ops.wm.save_as_mainfile(filepath={blend!r})
result = {{"version": bpy.app.version_string, "background": bpy.app.background}}
"""

READ_BACK = """
import bpy
result = {"found": "Smoke" in bpy.data.objects}
"""


def blender_pids() -> set[str]:
    out = subprocess.run(["pgrep", "-x", "blender"], capture_output=True, text=True).stdout
    return set(out.split())


async def call(session: ClientSession, tool: str, **args: str) -> str:
    res = await session.call_tool(tool, args)
    text = "\n".join(getattr(c, "text", f"<{c.type}>") for c in res.content)
    if res.isError:
        sys.exit(f"{tool} failed: {text}")
    return text


async def main() -> None:
    before = blender_pids()
    with tempfile.TemporaryDirectory() as tmp:
        png, blend = pathlib.Path(tmp, "smoke.png"), pathlib.Path(tmp, "smoke.blend")
        async with stdio_client(StdioServerParameters(command=LAUNCHER)) as (read, write):
            async with ClientSession(read, write) as session:
                await session.initialize()
                print("tools:", len((await session.list_tools()).tools))
                print(await call(session, "execute_blender_code",
                                 code=BUILD_SCENE.format(png=str(png), blend=str(blend))))
                if not png.is_file() or png.read_bytes()[:4] != b"\x89PNG":
                    sys.exit("no PNG was rendered")
                if not blend.is_file():
                    sys.exit("no .blend was saved")
                text = await call(session, "execute_blender_code_for_cli",
                                  blend_file=str(blend), code=READ_BACK)
                if "true" not in text.lower():
                    sys.exit(f"the saved .blend does not hold the new object: {text}")
    for _ in range(50):
        if not blender_pids() - before:
            break
        await asyncio.sleep(0.1)
    else:
        sys.exit("a Blender process outlived the MCP server")
    print("blender-mcp smoke test ok")


asyncio.run(asyncio.wait_for(main(), 240))
