#!/usr/bin/env python3
"""Records what a vanilla Minecraft server sends a joining player, for the waiting room of the bridge.

For each version it runs Mojang's own server in a scratch directory, builds each island of `limbo_island.py`
in an empty world, joins it once and keeps the packets the waiting room replays. So the packets are right by
construction, and a new Minecraft version needs one run of this script and one line in `rooms.rs`:

    crates/agent/tools/record_limbo.py --java /path/to/java --accept-eula 26.4.1

Running the server means accepting https://aka.ms/MinecraftEULA. File format: see `rooms.rs`.
"""

import argparse
import json
import pathlib
import queue
import socket
import struct
import subprocess
import threading
import time
import urllib.request
import uuid
import zipfile
import zlib

from limbo_island import ISLANDS, commands, rules

MANIFEST = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"
ROOMS = pathlib.Path(__file__).parent.parent / "src/bridge/minecraft/limbo/rooms"
# Releases that speak one protocol: the client says which of these packs it has.
PACKS = {
    766: ["1.20.5", "1.20.6"], 767: ["1.21", "1.21.1"], 768: ["1.21.2", "1.21.3"], 772: ["1.21.7", "1.21.8"],
    773: ["1.21.9", "1.21.10"], 775: ["26.1", "26.1.1", "26.1.2"],
}
# Packets the room writes itself, in the order the file lists their ids.
WRITTEN = ["keep_alive", "transfer", "disconnect", "boss_event", "set_action_bar_text", "set_title_text",
           "set_subtitle_text", "set_titles_animation"]
CONFIGURATION = {"update_enabled_features", "registry_data", "update_tags"}
PLAY = {"login", "player_abilities", "set_time", "set_default_spawn_position", "set_chunk_cache_center",
        "game_event", "player_position", "level_chunk_with_light"}
# Of those, the ones that belong to an island; the rest is recorded once.
OF_ISLAND = {"set_time", "player_position"}
ELSEWHERE = "elsewhere"
PROPERTIES = """online-mode=false
white-list=false
network-compression-threshold=-1
level-type=minecraft\\:flat
generator-settings={"layers"\\:[],"biome"\\:"minecraft\\:the_void"}
generate-structures=false
gamemode=adventure
force-gamemode=true
difficulty=peaceful
spawn-monsters=false
view-distance=3
simulation-distance=3
spawn-protection=0
allow-flight=true
"""


def varint(value):
    value &= 0xFFFFFFFF
    out = b""
    while value > 0x7F:
        out += bytes([value & 0x7F | 0x80])
        value >>= 7
    return out + bytes([value])


def read_varint(read):
    value = shift = 0
    while True:
        byte = read(1)[0]
        value |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            return value


def string(text):
    raw = text.encode()
    return varint(len(raw)) + raw


def framed(packet, data):
    body = varint(packet) + data
    return varint(len(body)) + body


class Client:
    """Just enough of a client to reach the world."""

    def __init__(self, port):
        self.stream = socket.create_connection(("127.0.0.1", port), timeout=30).makefile("rwb")

    def exactly(self, count):
        data = self.stream.read(count)
        if len(data) != count:
            raise EOFError("the server closed the connection")
        return data

    def send(self, packet, data=b""):
        self.stream.write(framed(packet, data))
        self.stream.flush()

    def receive(self):
        body = self.exactly(read_varint(self.exactly))
        at = iter(body)
        packet = read_varint(lambda _: bytes([next(at)]))
        return packet, bytes(at)


def record(port, protocol, ids, view, console):
    """Joins and returns the end of the login answer, the end of the packet that sends a player elsewhere, the
    configuration packets before and after the client's list of packs, the play packets every island shares, and
    those of this one."""
    client = Client(port)
    client.send(0, varint(protocol) + string("localhost") + struct.pack(">H", port) + varint(2))
    client.send(0, string("Demand") + uuid.uuid4().bytes)
    packet, data = client.receive()
    assert packet == 2, f"login answered with {packet}: {data[:200]}"
    login_tail = data[16 + len(string("Demand")):]
    client.send(3)

    names = {entry["protocol_id"]: name.split(":")[1] for name, entry in ids["configuration"]["clientbound"].items()}
    offered, configuration = [], []
    while True:
        packet, data = client.receive()
        name = names[packet]
        if name == "select_known_packs":
            client.send(7, data)
            if protocol in PACKS:
                packs = [string("minecraft") + string("core") + string(version) for version in PACKS[protocol]]
                data = varint(len(packs)) + b"".join(packs)
            offered, configuration = [*configuration, framed(packet, data)], []
            continue
        if name in CONFIGURATION:
            configuration.append(framed(packet, data))
        if name == "finish_configuration":
            configuration.append(framed(packet, data))
            client.send(3)
            break

    names = {entry["protocol_id"]: name.split(":")[1] for name, entry in ids["play"]["clientbound"].items()}
    first, chunks, seen = [], {}, set()
    deadline = time.monotonic() + 30
    while len(chunks) < 9 or not {"player_position", "game_event", "set_time"} <= seen:
        assert time.monotonic() < deadline, f"no world after 30 s: {seen}, {len(chunks)} chunks"
        packet, data = client.receive()
        name = names[packet]
        if name == "level_chunk_with_light":
            x, z = struct.unpack(">ii", data[:8])
            if abs(x) <= 1 and abs(z) <= 1:
                chunks[x, z] = framed(packet, data)
            continue
        # Of the game events only 13 matters: the client starts to wait for chunks.
        if name not in PLAY or name in seen or name == "game_event" and data[0] != 13:
            continue
        if name == "login":
            # The last field says chat is signed: without it the client warns that it is not.
            data = data[:-1] + b"\x01"
        if name == "player_position":
            data = placed(protocol, view, data)
        seen.add(name)
        first.append((name, framed(packet, data)))
    first.sort(key=lambda entry: entry[0] != "login")

    console(f"transfer {ELSEWHERE} 25565 Demand")
    while names[packet] != "transfer":
        packet, data = client.receive()
    transfer_tail = data.removeprefix(string(ELSEWHERE) + varint(25565))
    shared = [data for name, data in first if name not in OF_ISLAND]
    own = [data for name, data in first if name in OF_ISLAND] + list(chunks.values())
    return login_tail, transfer_tail, offered, configuration, shared, own


def placed(protocol, view, data):
    """The position packet with the player where the island looks best."""
    x, y, z, yaw, pitch = view
    if protocol < 768:
        return struct.pack(">dddff", x, y, z, yaw, pitch) + data[32:]
    return data[:-60] + struct.pack(">ddddddff", x, y, z, 0, 0, 0, yaw, pitch) + data[-4:]


def serve(java, folder, port, protocol, ids):
    """Runs the server, builds the islands one after another and records a join of each."""
    server = subprocess.Popen([java, "-Xmx1500M", "-jar", "server.jar", "nogui"], cwd=folder, text=True,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    lines = queue.Queue()
    threading.Thread(target=lambda: [lines.put(line) for line in server.stdout], daemon=True).start()

    def wait_for(text, seconds):
        deadline = time.monotonic() + seconds
        while True:
            line = lines.get(timeout=max(0.1, deadline - time.monotonic()))
            if text in line:
                return

    def console(command):
        server.stdin.write(command + "\n")
        server.stdin.flush()

    try:
        wait_for("Done (", 240)
        for command in rules():
            console(command)
        joins = []
        for name, island in ISLANDS.items():
            for command in (*commands(island), f"say built {name}"):
                console(command)
            wait_for(f"built {name}", 60)
            time.sleep(3)  # The light is worked out in the background.
            joins.append(record(port, protocol, ids, island.view, console))
            wait_for("lost connection", 30)
        return *joins[0][:-1], *(join[-1] for join in joins)
    finally:
        server.communicate("stop\n", timeout=60)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--java", default="java")
    parser.add_argument("--port", type=int, default=25599, help="another one for each run beside this")
    parser.add_argument("--work", type=pathlib.Path, default=pathlib.Path("/tmp/record-limbo"))
    parser.add_argument("--accept-eula", action="store_true", required=True)
    parser.add_argument("versions", nargs="+")
    args = parser.parse_args()
    manifest = {entry["id"]: entry["url"] for entry in json.load(urllib.request.urlopen(MANIFEST))["versions"]}
    ROOMS.mkdir(parents=True, exist_ok=True)
    for version in args.versions:
        folder = args.work / version
        folder.mkdir(parents=True, exist_ok=True)
        jar = folder / "server.jar"
        if not jar.exists():
            url = json.load(urllib.request.urlopen(manifest[version]))["downloads"]["server"]["url"]
            urllib.request.urlretrieve(url, jar)
        protocol = json.loads(zipfile.ZipFile(jar).read("version.json"))["protocol_version"]
        # 1.20.5 and 1.20.6 cannot list their packets, but have the ids of 1.21.
        reports = (folder if protocol != 766 else args.work / "1.21.1") / "generated/reports/packets.json"
        if not reports.exists() and protocol != 766:
            subprocess.run([args.java, "-DbundlerMainClass=net.minecraft.data.Main", "-jar", "server.jar", "--reports"],
                           cwd=folder, check=True, stdout=subprocess.DEVNULL)
        ids = json.loads(reports.read_text())
        (folder / "eula.txt").write_text("eula=true\n")
        (folder / "server.properties").write_text(f"server-port={args.port}\n{PROPERTIES}")
        login_tail, transfer_tail, *phases = serve(args.java, folder, args.port, protocol, ids)
        clientbound = ids["play"]["clientbound"]
        room = b"".join(varint(clientbound[f"minecraft:{name}"]["protocol_id"]) for name in WRITTEN)
        room += varint(len(login_tail)) + login_tail + varint(len(transfer_tail)) + transfer_tail
        # The configuration in two parts, the start of the world, and each island.
        for packets in phases:
            room += varint(len(packets)) + b"".join(packets)
        packed = zlib.compress(room, 9)
        (ROOMS / f"{protocol}.bin").write_bytes(packed)
        print(f"{version}: protocol {protocol}, {len(room)} bytes, {len(packed)} packed", flush=True)


if __name__ == "__main__":
    main()
