"""Generate original 16x16 pixel-art textures and 256x256 icon.png for Apotheosis Horizon."""

from __future__ import annotations

import math
import os
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent / "mod"
TEX_BLOCK = ROOT / "assets" / "apotheosis" / "textures" / "block"
TEX_ITEM = ROOT / "assets" / "apotheosis" / "textures" / "item"


def write_png(path: Path, width: int, height: int, rgba: bytearray) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    raw = bytearray()
    stride = width * 4
    for y in range(height):
        raw.append(0)
        raw.extend(rgba[y * stride : (y + 1) * stride])

    def chunk(tag: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), 9)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")
    path.write_bytes(png)


def make_canvas(w: int = 16, h: int = 16) -> bytearray:
    return bytearray(w * h * 4)


def put(buf: bytearray, w: int, x: int, y: int, c: tuple[int, int, int, int]) -> None:
    if 0 <= x < w and 0 <= y < (len(buf) // (w * 4)):
        i = (y * w + x) * 4
        buf[i : i + 4] = bytes(c)


def shade(c: tuple[int, int, int], f: float, a: int = 255) -> tuple[int, int, int, int]:
    return (
        max(0, min(255, int(c[0] * f))),
        max(0, min(255, int(c[1] * f))),
        max(0, min(255, int(c[2] * f))),
        a,
    )


def gen_salvaging_table() -> None:
    # Side: dark oak frame, iron trim, recessed workbench plank texture
    side = make_canvas()
    wood = (118, 79, 44)
    iron = (138, 146, 156)
    for y in range(16):
        for x in range(16):
            grain = 0.92 + 0.14 * math.sin(x * 1.1 + y * 0.4)
            c = shade(wood, grain)
            if y < 2 or y == 5:
                c = shade(iron, 0.95 if (x + y) % 2 == 0 else 0.82)
            elif y in (2, 3, 4):
                c = shade(wood, 0.78 + 0.1 * ((x * 3 + y) % 3) / 2.0)
                if x in (0, 15):
                    c = shade(iron, 0.75)
            elif x in (0, 1, 14, 15) and y >= 6:
                c = shade(wood, 0.68 + 0.08 * (y % 2))
            elif y in (11, 12):
                c = shade(wood, 0.85)
            if (x, y) in ((2, 3), (13, 3), (2, 12), (13, 12)):
                c = shade(iron, 1.15)
            put(side, 16, x, y, c)
    write_png(TEX_BLOCK / "salvaging_table_side.png", 16, 16, side)

    # Top: iron-rimmed oak tabletop with dark forged salvage grate + copper rivets
    top = make_canvas()
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                c = shade(iron, 0.85 if (x + y) % 2 == 0 else 0.72)
            elif x in (1, 14) or y in (1, 14):
                c = shade(wood, 0.88 + 0.08 * ((x + y) % 2))
            elif 3 <= x <= 12 and 3 <= y <= 12:
                # Salvage anvil plate with cross-cut grooves
                if x in (3, 12) or y in (3, 12):
                    c = shade(iron, 1.05)
                elif x in (7, 8) or y in (7, 8):
                    c = shade((56, 62, 70), 0.95)
                else:
                    c = shade((88, 96, 108), 0.9 + 0.12 * ((x + y) % 2))
            else:
                c = shade(wood, 0.95 + 0.06 * ((x * 2 + y) % 2))
            if (x, y) in ((2, 2), (13, 2), (2, 13), (13, 13)):
                c = (210, 142, 68, 255)
            put(top, 16, x, y, c)
    write_png(TEX_BLOCK / "salvaging_table_top.png", 16, 16, top)


def gen_reforging_table() -> None:
    # Side: dark deepslate stone pedestal + gilded amethyst runes
    side = make_canvas()
    slate = (66, 70, 82)
    gold = (226, 182, 66)
    arcane = (164, 86, 240)
    for y in range(16):
        for x in range(16):
            noise = 0.88 + 0.16 * (((x * 7 + y * 13) % 5) / 4.0)
            c = shade(slate, noise)
            if y in (0, 1):
                c = shade((92, 98, 114), 1.05 if (x + y) % 2 == 0 else 0.92)
            elif y == 2 or y == 5:
                c = shade(gold, 0.95 if x % 2 == 0 else 0.82)
            elif y in (3, 4) and x in (4, 5, 10, 11):
                c = shade(arcane, 1.05 if y == 3 else 0.85)
            elif y >= 13:
                c = shade(slate, 0.72 + 0.08 * ((x + y) % 2))
            elif y in (8, 9) and x in (7, 8):
                c = shade(arcane, 1.15)
            put(side, 16, x, y, c)
    write_png(TEX_BLOCK / "simple_reforging_table_side.png", 16, 16, side)

    # Top: forged anvil crown + gold inlay + glowing arcane sigil in center
    top = make_canvas()
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                c = shade(gold, 0.9 if (x + y) % 2 == 0 else 0.78)
            elif 4 <= x <= 11 and 2 <= y <= 13:
                # Anvil top surface
                dist = math.hypot(x - 7.5, y - 7.5)
                if dist < 2.2:
                    c = shade(arcane, 1.15 if dist < 1.3 else 0.9)
                elif x in (4, 11) or y in (2, 13):
                    c = shade((112, 118, 134), 1.05)
                else:
                    c = shade((78, 84, 98), 0.92 + 0.1 * ((x + y) % 2))
            else:
                c = shade(slate, 0.86 + 0.1 * ((x * 3 + y) % 3) / 2.0)
            put(top, 16, x, y, c)
    write_png(TEX_BLOCK / "simple_reforging_table_top.png", 16, 16, top)


def gen_faceted_gem(path: Path, base: tuple[int, int, int], core: tuple[int, int, int]) -> None:
    buf = make_canvas()
    for y in range(16):
        for x in range(16):
            dx = abs(x - 7.5)
            dy = abs(y - 7.5)
            # Octagonal faceted jewel silhouette
            if dx + dy <= 6.8 and dx <= 5.2 and dy <= 6.2:
                if dx + dy >= 5.6 or dx >= 4.6 or dy >= 5.6:
                    c = shade(base, 0.45)  # dark outline
                elif dx + dy <= 2.3:
                    c = shade(core, 1.15)  # bright inner facet
                elif x < 7.5 and y < 7.5:
                    c = shade(base, 1.25)  # top-left highlight
                elif x > 7.5 and y > 7.5:
                    c = shade(base, 0.72)  # bottom-right shadow
                else:
                    c = shade(base, 0.98)
                if (x, y) in ((5, 4), (6, 4), (5, 5)):
                    c = (255, 255, 255, 255)  # specular glint
                put(buf, 16, x, y, c)
    write_png(path, 16, 16, buf)


def gen_dust(path: Path, palette: list[tuple[int, int, int]]) -> None:
    buf = make_canvas()
    # Mound of sparkling powder
    for y in range(16):
        for x in range(16):
            dx = (x - 7.5) / 5.8
            dy = (y - 9.0) / 4.2
            d = dx * dx + dy * dy
            if d <= 1.0 and y <= 13:
                idx = (x * 5 + y * 3) % len(palette)
                f = 1.2 - 0.45 * d + (0.15 if y < 8 else -0.1)
                c = shade(palette[idx], f)
                if d > 0.75:
                    c = shade(palette[0], 0.5)
                put(buf, 16, x, y, c)
    # Floating sparkles
    for sx, sy in ((4, 4), (11, 3), (7, 2), (12, 6)):
        put(buf, 16, sx, sy, shade(palette[-1], 1.25))
    write_png(path, 16, 16, buf)


def gen_scrap_metal() -> None:
    buf = make_canvas()
    base = (152, 160, 170)
    mask = [
        "................",
        "................",
        ".....XXXX.......",
        "....XHHHHX......",
        "...XHBBBBHX.....",
        "..XHBSSBBBHX....",
        "..XBBSSBBBBX....",
        "...XBBBBBSSX....",
        "....XBBBSSX.....",
        "...XHBBBSSX.....",
        "..XHHBBSSX......",
        "..XBBSSSX.......",
        "...XXXXX........",
        "................",
        "................",
        "................",
    ]
    for y, row in enumerate(mask):
        for x, ch in enumerate(row):
            if ch == "X":
                put(buf, 16, x, y, shade(base, 0.42))
            elif ch == "H":
                put(buf, 16, x, y, shade(base, 1.28))
            elif ch == "B":
                put(buf, 16, x, y, shade(base, 0.96))
            elif ch == "S":
                put(buf, 16, x, y, shade(base, 0.68))
    write_png(TEX_ITEM / "mysterious_scrap_metal.png", 16, 16, buf)


def gen_fabric() -> None:
    buf = make_canvas()
    base = (72, 168, 92)
    for y in range(3, 14):
        for x in range(2, 14):
            wave = int(round(math.sin((x + y) * 0.5)))
            if y == 3 or y == 13 or x == 2 or x == 13:
                if (x + y) % 5 != 0:
                    put(buf, 16, x, y, shade(base, 0.45))
            else:
                f = 1.05 if (x + y + wave) % 2 == 0 else 0.84
                if x < 6 and y < 7:
                    f *= 1.15
                put(buf, 16, x, y, shade(base, f))
    write_png(TEX_ITEM / "timeworn_fabric.png", 16, 16, buf)


def gen_crystal_shard() -> None:
    buf = make_canvas()
    base = (82, 148, 255)
    for y in range(1, 15):
        half = max(1, int(4.5 - abs(y - 8) * 0.65))
        for x in range(8 - half, 8 + half):
            if x == 8 - half or x == 8 + half - 1 or y in (1, 14):
                c = shade(base, 0.45)
            elif x < 8:
                c = shade(base, 1.25)
            else:
                c = shade(base, 0.8)
            if x == 7 and 4 <= y <= 7:
                c = (230, 245, 255, 255)
            put(buf, 16, x, y, c)
    write_png(TEX_ITEM / "luminous_crystal_shard.png", 16, 16, buf)


def gen_godforged_pearl() -> None:
    buf = make_canvas()
    outer = (238, 128, 34)
    inner = (255, 226, 122)
    for y in range(16):
        for x in range(16):
            d = math.hypot(x - 7.5, y - 7.5)
            if d <= 5.8:
                if d >= 4.9:
                    c = shade(outer, 0.48)
                elif d <= 2.3:
                    c = shade(inner, 1.1)
                else:
                    c = shade(outer, 1.15 - 0.1 * d)
                if math.hypot(x - 5.5, y - 5.2) < 1.3:
                    c = (255, 255, 240, 255)
                put(buf, 16, x, y, c)
    write_png(TEX_ITEM / "godforged_pearl.png", 16, 16, buf)


def gen_sigil_colored(path: Path, parch: tuple[int, int, int], rune: tuple[int, int, int]) -> None:
    buf = make_canvas()
    for y in range(2, 14):
        for x in range(3, 13):
            if x in (3, 12) or y in (2, 13):
                put(buf, 16, x, y, shade(parch, 0.48))
            else:
                f = 1.04 if (x + y) % 2 == 0 else 0.94
                put(buf, 16, x, y, shade(parch, f))
    for y in range(5, 11):
        for x in range(5, 11):
            if abs(x - 7.5) + abs(y - 7.5) in (2.0, 3.0):
                put(buf, 16, x, y, shade(rune, 1.05))
    put(buf, 16, 7, 7, shade(rune, 1.35))
    put(buf, 16, 8, 8, shade(rune, 1.35))
    write_png(path, 16, 16, buf)


def gen_full_reforging_table() -> None:
    side = make_canvas()
    obs = (34, 24, 48)
    gold = (238, 186, 52)
    mythic = (242, 120, 32)
    for y in range(16):
        for x in range(16):
            noise = 0.85 + 0.2 * (((x * 5 + y * 11) % 4) / 3.0)
            c = shade(obs, noise)
            if y in (0, 1):
                c = shade(gold, 1.05 if (x + y) % 2 == 0 else 0.88)
            elif y in (2, 5, 13):
                c = shade(gold, 0.92 if x % 2 == 0 else 0.78)
            elif y in (3, 4) and x in (3, 4, 7, 8, 11, 12):
                c = shade(mythic, 1.1 if y == 3 else 0.88)
            elif y in (7, 8, 9) and x in (6, 7, 8, 9):
                c = shade(mythic, 1.15 if y == 8 else 0.85)
            put(side, 16, x, y, c)
    write_png(TEX_BLOCK / "reforging_table_side.png", 16, 16, side)

    top = make_canvas()
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                c = shade(gold, 0.95 if (x + y) % 2 == 0 else 0.8)
            elif 3 <= x <= 12 and 2 <= y <= 13:
                dist = math.hypot(x - 7.5, y - 7.5)
                if dist < 2.6:
                    c = shade(mythic, 1.2 if dist < 1.5 else 0.95)
                elif x in (3, 12) or y in (2, 13):
                    c = shade(gold, 0.9)
                else:
                    c = shade((54, 44, 72), 0.92 + 0.12 * ((x + y) % 2))
            else:
                c = shade(obs, 0.95 + 0.1 * ((x + y) % 2))
            put(top, 16, x, y, c)
    write_png(TEX_BLOCK / "reforging_table_top.png", 16, 16, top)


def gen_gem_cutting_table() -> None:
    side = make_canvas()
    wood = (132, 92, 54)
    steel = (146, 162, 178)
    teal = (66, 198, 212)
    for y in range(16):
        for x in range(16):
            c = shade(wood, 0.9 + 0.14 * math.sin(x * 0.9 + y * 0.4))
            if y in (0, 1, 2):
                c = shade(steel, 0.95 if (x + y) % 2 == 0 else 0.82)
            elif y in (3, 4) and x in (6, 7, 8, 9):
                c = shade(teal, 1.05)
            elif x in (1, 2, 13, 14) and y >= 6:
                c = shade(wood, 0.72 + 0.08 * (y % 2))
            put(side, 16, x, y, c)
    write_png(TEX_BLOCK / "gem_cutting_table_side.png", 16, 16, side)

    top = make_canvas()
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                c = shade(wood, 0.72)
            elif 5 <= x <= 10 and 7 <= y <= 8:
                c = shade(steel, 1.15 if (x + y) % 2 == 0 else 0.88)
            elif math.hypot(x - 7.5, y - 4.0) < 2.2:
                c = shade(teal, 1.15)
            else:
                c = shade(wood, 0.96 + 0.08 * ((x + y) % 2))
            put(top, 16, x, y, c)
    write_png(TEX_BLOCK / "gem_cutting_table_top.png", 16, 16, top)


def gen_augmenting_table() -> None:
    side = make_canvas()
    obs = (28, 22, 46)
    amethyst = (178, 86, 248)
    cyan = (96, 224, 248)
    for y in range(16):
        for x in range(16):
            c = shade(obs, 0.9 + 0.14 * (((x * 3 + y * 7) % 4) / 3.0))
            if y in (2, 3) or y in (12, 13):
                c = shade(amethyst, 0.9 if (x + y) % 2 == 0 else 0.74)
            elif 5 <= y <= 10 and x in (7, 8):
                c = shade(cyan, 1.1 if y % 2 == 0 else 0.85)
            put(side, 16, x, y, c)
    write_png(TEX_BLOCK / "augmenting_table_side.png", 16, 16, side)

    top = make_canvas()
    for y in range(16):
        for x in range(16):
            d = math.hypot(x - 7.5, y - 7.5)
            if d < 2.8:
                c = shade(cyan, 1.2 if d < 1.5 else 0.95)
            elif d < 5.5 and (abs(x - 7.5) < 1.2 or abs(y - 7.5) < 1.2):
                c = shade(amethyst, 1.1)
            elif x in (1, 14) or y in (1, 14):
                c = shade(amethyst, 0.85)
            else:
                c = shade(obs, 0.95 + 0.1 * ((x + y) % 2))
            put(top, 16, x, y, c)
    write_png(TEX_BLOCK / "augmenting_table_top.png", 16, 16, top)


def gen_sigil() -> None:
    gen_sigil_colored(TEX_ITEM / "sigil_of_rebirth.png", (226, 208, 166), (158, 68, 232))
    gen_sigil_colored(TEX_ITEM / "sigil_of_socketing.png", (214, 226, 236), (62, 186, 242))
    gen_sigil_colored(TEX_ITEM / "sigil_of_withdrawal.png", (236, 214, 194), (232, 118, 42))
    gen_sigil_colored(TEX_ITEM / "sigil_of_enhancement.png", (226, 206, 242), (214, 62, 240))


def gen_icon_png() -> None:
    # 256x256 rounded-square launcher icon with dark obsidian gradient + glowing mythic gem & anvil motif
    w = h = 256
    buf = make_canvas(w, h)
    r_corner = 42.0
    for y in range(h):
        for x in range(w):
            # Signed distance for rounded square
            qx = abs(x - 127.5) - (127.5 - r_corner)
            qy = abs(y - 127.5) - (127.5 - r_corner)
            dist = math.hypot(max(qx, 0.0), max(qy, 0.0)) + min(max(qx, qy), 0.0) - r_corner
            if dist > 1.0:
                continue
            alpha = 255 if dist < -1.0 else int(max(0.0, min(1.0, (1.0 - dist) * 0.5)) * 255)
            # Radial background glow
            rad = math.hypot(x - 128.0, y - 120.0) / 140.0
            bg_r = int(26 + max(0.0, 1.0 - rad) * 62)
            bg_g = int(18 + max(0.0, 1.0 - rad) * 28)
            bg_b = int(42 + max(0.0, 1.0 - rad) * 86)
            r, g, b = bg_r, bg_g, bg_b

            # Golden inner border ring
            if -12.0 <= dist <= -5.0:
                r, g, b = 224, 168, 62

            # Central faceted mythic crystal (diamond)
            dx = abs(x - 128.0)
            dy = abs(y - 120.0)
            if dx * 1.15 + dy <= 74.0 and dx <= 58.0 and dy <= 74.0:
                if dx * 1.15 + dy >= 66.0:
                    r, g, b = 96, 36, 16
                elif dx * 1.15 + dy <= 28.0:
                    r, g, b = 255, 224, 132
                elif x < 128 and y < 120:
                    r, g, b = 250, 152, 52
                elif x >= 128 and y >= 120:
                    r, g, b = 178, 72, 22
                else:
                    r, g, b = 224, 114, 34
                # Specular glint
                if math.hypot(x - 108.0, y - 92.0) < 12.0:
                    r, g, b = 255, 248, 220

            put(buf, w, x, y, (r, g, b, alpha))
    write_png(ROOT / "icon.png", w, h, buf)


def main() -> None:
    gen_salvaging_table()
    gen_reforging_table()
    gen_full_reforging_table()
    gen_gem_cutting_table()
    gen_augmenting_table()
    gen_faceted_gem(TEX_ITEM / "gem_combatant.png", (222, 58, 58), (255, 186, 156))
    gen_faceted_gem(TEX_ITEM / "gem_guardian.png", (62, 162, 232), (186, 236, 255))
    gen_faceted_gem(TEX_ITEM / "gem_earth.png", (68, 198, 96), (192, 255, 198))
    gen_faceted_gem(TEX_ITEM / "gem_brawler.png", (242, 152, 42), (255, 228, 148))
    gen_faceted_gem(TEX_ITEM / "gem_tyrannical.png", (176, 56, 226), (236, 174, 255))
    gen_faceted_gem(TEX_ITEM / "gem_vampiric.png", (162, 18, 48), (242, 92, 122))
    gen_faceted_gem(TEX_ITEM / "gem_marksman.png", (52, 212, 196), (186, 255, 246))
    gen_dust(TEX_ITEM / "gem_dust.png", [(184, 116, 246), (112, 212, 248), (248, 216, 128)])
    gen_dust(TEX_ITEM / "arcane_sands.png", [(174, 62, 218), (218, 92, 246), (242, 178, 255)])
    gen_scrap_metal()
    gen_fabric()
    gen_crystal_shard()
    gen_godforged_pearl()
    gen_sigil()
    gen_icon_png()
    print("Generated all Apotheosis v0.2.0 textures and icon.png successfully.")


if __name__ == "__main__":
    main()
