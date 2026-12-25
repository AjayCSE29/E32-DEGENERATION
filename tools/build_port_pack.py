#!/usr/bin/env python3
"""Build the ESP32 port asset pack from the recovered host reference.

The generated pack is the only runtime input used by the firmware.  It contains
original UI/character textures, raw splash logos, a text table, and baked
animation frames for the flat-plane scene.
"""
import json
import math
import os
import struct
import sys

WS = os.environ.get('E32_HOST_WS', '/home/ajay/E32/e32_first_playable_visual_recovery_step1')
DATA = os.environ.get('E32_HOST_DATA', WS + '_data')
sys.path.insert(0, WS + '/runtime')

from flat_plane import FlatPlanePlayable
from localisation import Localisation
from input_system import InputState
import e32lib
from PIL import Image

OUT = os.path.join(os.path.dirname(__file__), '..', 'src', 'assets', 'port_pack.bin')

MENU_HASHES = [0x4c849e4e, 0xb6a3487b, 0xf5e82238]
LEON_HASHES = [0x7949cf7f, 0xd311293a, 0x584e8e6c]
PORTRAIT_HASHES = [0x3a9c01e8, 0x04bb8432]
PLANE_HASH = 0x504c414e  # 'PLAN'
ANIM_HASH = 0x414e494d   # 'ANIM'
TEXT_HASH = 0x54455854   # 'TEXT'
CAPCOM_HASH = 0x43415043 # 'CAPC'
AIRPLAY_HASH = 0x41495250 # 'AIRP'

# clip name, animation hash, loop
CLIPS = [
    ('idle', 'b49f6410', True),
    ('turn', '0c316298', True),
    ('run', 'd7feda84', True),
    ('walkback', '0421d412', True),
    ('aim', '65317543', True),
    ('shoot', '78a915f9', False),
    ('reload', '8b3ebbc3', False),
]
FPS = 12

LEON_BASE = [(62, 76, 78), (30, 28, 26), (92, 94, 68)]
PISTOL_BASE = [(92, 94, 102), (68, 70, 78), (58, 50, 42), (78, 80, 88)]
BASE_COLORS = LEON_BASE + PISTOL_BASE


def group(path):
    _, _, res = e32lib.parse_group(open(path, 'rb').read())
    return res


def texture_bodies(path):
    return {r['name_hash']: r['body'] for r in group(path) if r['class_name'] == 'CIwTexture'}


def plane_body():
    width = height = 64
    pitch = width // 2
    body = bytearray(0x38 + pitch * height)
    struct.pack_into('<H', body, 0x0d, width)
    struct.pack_into('<H', body, 0x0f, height)
    struct.pack_into('<H', body, 0x11, pitch)
    palette = [(86, 92, 96, 255), (116, 122, 126, 255)] + [(0, 0, 0, 0)] * 14
    for i, (r, g, b, a) in enumerate(palette):
        v = ((r >> 4) << 12) | ((g >> 4) << 8) | ((b >> 4) << 4) | (a >> 4)
        struct.pack_into('<H', body, 0x16 + i * 2, v)
    for y in range(height):
        for x in range(width):
            idx = 1 if (((x // 8) + (y // 8)) & 1) else 0
            off = 0x38 + y * pitch + (x >> 1)
            if (x & 1) == 0:
                body[off] = (body[off] & 0xF0) | idx
            else:
                body[off] = (body[off] & 0x0F) | (idx << 4)
    return bytes(body)


def raw_rgba4444(path):
    im = Image.open(path).convert('RGBA')
    out = bytearray(b'E32R' + struct.pack('<HH', im.width, im.height))
    for r, g, b, a in im.getdata():
        v = ((r >> 4) << 12) | ((g >> 4) << 8) | ((b >> 4) << 4) | (a >> 4)
        out += struct.pack('<H', v)
    return bytes(out)


def text_body():
    loc = Localisation()
    entries = []
    entries += loc.narration_lines()
    for speaker, text in loc.dialogue_lines():
        entries.append(speaker)
        entries.append(text)
    entries += [r['text'] for r in loc.menu_labels]
    entries += [loc.communications['text'], loc.objective_label['text'], loc.objective['text']]
    entries += ['OBJECTIVE', 'LOCATE THE VIP LOUNGE']
    data = b'\0'.join(s.encode('utf-8') for s in entries)
    offsets = []
    o = 0
    for s in entries:
        offsets.append(o)
        o += len(s.encode('utf-8')) + 1
    out = bytearray(struct.pack('<H', len(entries)))
    for off in offsets:
        out += struct.pack('<H', off)
    out += data
    return bytes(out)


def _mat_transform(m, p):
    return [sum(m[r][k] * p[k] for k in range(3)) + m[r][3] for r in range(3)]


def anim_body():
    playable = FlatPlanePlayable(160, 128, localisation=Localisation())
    for _ in range(40):
        playable.step(InputState(), 1 / 30.0)
    core = playable.core
    model = core.leon['model']
    ground = float(core.ground_y)
    pos = core.controller.position_q12
    yaw = core.controller.yaw_rad
    c, s = math.cos(yaw), math.sin(yaw)

    def to_local(p, shift):
        dx = p[0] - pos[0]
        dz = p[2] - pos[2]
        return (c * dx - s * dz, p[1] + shift - ground, s * dx + c * dz)

    def pistol_tris(globals_, shift):
        hg = globals_[12]

        def h2m(p):
            return [sum(hg[r][k] * p[k] for k in range(3)) + hg[r][3] for r in range(3)]

        def box(x0, x1, y0, y1, z0, z1, mat):
            cp = [(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0),
                  (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)]
            faces = ((0, 1, 2), (0, 2, 3), (4, 6, 5), (4, 7, 6),
                     (0, 4, 5), (0, 5, 1), (1, 5, 6), (1, 6, 2),
                     (2, 6, 7), (2, 7, 3), (3, 7, 4), (3, 4, 0))
            out = []
            for i, j, k in faces:
                P = [core._model_to_world(h2m(cp[i])),
                     core._model_to_world(h2m(cp[j])),
                     core._model_to_world(h2m(cp[k]))]
                out.append((tuple(to_local(p, shift) for p in P), mat))
            return out

        return (box(120, 330, -10, 35, -22, 22, 3) +
                box(330, 365, 5, 25, -10, 10, 4) +
                box(55, 155, -155, 5, -22, 22, 5) +
                box(155, 215, -75, -5, -7, 7, 6))

    tri_idx = core.leon['tri_idx']
    tri_uv = core.leon['tri_uv']
    mat_seq = core.leon['mat_seq']
    static_tris = []
    for i, idx in enumerate(tri_idx):
        uv = tri_uv[i] or [(0, 0)] * 3
        uv = [(float(u) / 4096.0, float(v) / 4096.0) for u, v in uv]
        seq = int(mat_seq[i])
        static_tris.append((tuple(int(x) for x in idx), uv, seq if seq in (0, 1, 2) else 0))

    clips = []
    all_frames = []
    for name, chash, loop in CLIPS:
        clip = model.clip(chash)
        if clip is None:
            raise SystemExit('missing clip %s' % chash)
        dur = clip['duration_ticks'] / model.anim['ticks_per_second']
        n = max(2, int(round(dur * FPS)))
        frames = []
        for fi in range(n):
            t = dur * (fi / n if loop else fi / (n - 1))
            ticks = int(round(t * model.anim['ticks_per_second']))
            rots, shared, _ = model.sample(chash, ticks)
            globals_ = model.evaluate(rots, shared)
            body = model.skin_vertices(globals_)
            world = [core._model_to_world(p) for p in body]
            shift = ground - min(p[1] for p in world)
            verts = [to_local(p, shift) for p in world]
            pistol = pistol_tris(globals_, shift)
            for P, _mat in pistol:
                verts.extend(P)
            frames.append((tuple(int(round(x)) for p in verts for x in p), pistol))
        all_frames.append((chash, n, 1 if loop else 0, frames))

    # Static topology from the Leon mesh; append pistol triangles.
    vertex_count = 501 + 48 * 3
    triangle_count = len(static_tris) + 48
    indices = []
    uvs = []
    materials = []
    for idx, uv, mat in static_tris:
        indices.extend(idx)
        for u, v in uv:
            uvs.extend((u, v))
        materials.append(mat)
    for fi in range(48):
        base = 501 + fi * 3
        indices.extend((base, base + 1, base + 2))
        uvs.extend((0.0, 0.0, 0.0, 0.0, 0.0, 0.0))
        materials.append(3 + (fi // 12))

    out = bytearray(b'E32A')
    out += struct.pack('<HHHBB', len(all_frames), vertex_count, triangle_count, len(BASE_COLORS), 0)
    indices_off = len(out)
    for i in indices:
        out += struct.pack('<H', i)
    uvs_off = len(out)
    for u in uvs:
        out += struct.pack('<f', u)
    mats_off = len(out)
    out += bytes(materials)
    colors_off = len(out)
    for r, g, b in BASE_COLORS:
        out += bytes((r, g, b))
    clip_off = len(out)
    out += b'\0' * (12 * len(all_frames))
    frames_off = len(out)
    frame_offsets = []
    for chash, n, loop, frames in all_frames:
        frame_offsets.append(len(out))
        for flat, _pistol in frames:
            for v in flat:
                out += struct.pack('<h', max(-32768, min(32767, v)))
    for ci, (chash, n, loop, frames) in enumerate(all_frames):
        o = clip_off + ci * 12
        struct.pack_into('<IHHI', out, o, int(chash, 16), n, loop, frame_offsets[ci])
    return bytes(out)


def main():
    splash = texture_bodies(os.path.join(DATA, 'source', 'common__splash.group.bin'))
    fixed = texture_bodies(os.path.join(DATA, 'source', 'common__fixed_wav.group.bin'))
    leon = texture_bodies(os.path.join(DATA, 'source', 'common__characters__characters_main.group.bin'))
    items = []
    for h in MENU_HASHES:
        if h not in splash:
            raise SystemExit('missing menu texture %08x' % h)
        items.append((h, splash[h]))
    for h in LEON_HASHES:
        if h not in leon:
            raise SystemExit('missing Leon texture %08x' % h)
        items.append((h, leon[h]))
    for h in PORTRAIT_HASHES:
        if h not in fixed:
            raise SystemExit('missing portrait texture %08x' % h)
        items.append((h, fixed[h]))
    items.append((PLANE_HASH, plane_body()))
    items.append((CAPCOM_HASH, raw_rgba4444(os.path.join(WS, 'assets', 'splash', 'capcomlogo_rgba.png'))))
    items.append((AIRPLAY_HASH, raw_rgba4444(os.path.join(WS, 'assets', 'splash', 'airplaylogo_rgba.png'))))
    items.append((TEXT_HASH, text_body()))
    items.append((ANIM_HASH, anim_body()))

    out = bytearray(b'E32M' + struct.pack('<HHI', 1, len(items), 0))
    off = 12 + 12 * len(items)
    for h, b in items:
        out += struct.pack('<III', h, off, len(b))
        off += len(b)
    for _, b in items:
        out += b
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    open(OUT, 'wb').write(out)
    print('wrote', os.path.abspath(OUT), len(out), 'bytes')
    for h, b in items:
        print('  %08x %d' % (h, len(b)))


if __name__ == '__main__':
    main()
