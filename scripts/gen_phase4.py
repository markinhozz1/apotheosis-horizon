"""Generate Phase 4 (Potion Charms + Ender Lead) items, recipes, textures, and lang."""

from __future__ import annotations

import json
import math
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent / "mod"
ASSETS = ROOT / "assets" / "apotheosis"
DATA = ROOT / "data" / "apotheosis"
TEX_ITEM = ASSETS / "textures" / "item"


def write_json(path: Path, obj: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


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


def shade(c: tuple[int, int, int], f: float) -> tuple[int, int, int, int]:
    return (
        max(0, min(255, int(c[0] * f))),
        max(0, min(255, int(c[1] * f))),
        max(0, min(255, int(c[2] * f))),
        255,
    )


def gen_charm_tex(path: Path, gem: tuple[int, int, int]) -> None:
    buf = bytearray(16 * 16 * 4)
    gold = (232, 186, 58)
    for y in range(16):
        for x in range(16):
            # Top chain loop
            if 2 <= y <= 5 and abs(x - 7.5) in (1.5, 2.5):
                c = shade(gold, 0.95 if y < 4 else 0.78)
                i = (y * 16 + x) * 4
                buf[i : i + 4] = bytes(c)
                continue
            # Pendant body
            dx = abs(x - 7.5)
            dy = abs(y - 10.0)
            d = math.hypot(dx, dy)
            if d <= 4.8:
                if d >= 3.6:
                    c = shade(gold, 1.05 if y < 10 else 0.72)
                elif d <= 1.8:
                    c = shade(gem, 1.25)
                else:
                    c = shade(gem, 0.95)
                if (x, y) in ((6, 8), (6, 9)):
                    c = (255, 255, 255, 255)
                i = (y * 16 + x) * 4
                buf[i : i + 4] = bytes(c)
    write_png(path, 16, 16, buf)


def gen_ender_lead_tex(path: Path) -> None:
    buf = bytearray(16 * 16 * 4)
    ender = (36, 178, 152)
    gold = (232, 186, 58)
    for y in range(16):
        for x in range(16):
            # Curved leash loop + ender pearl clasp
            d1 = math.hypot(x - 6.0, y - 6.0)
            if 2.6 <= d1 <= 4.2:
                c = shade(ender, 1.1 if y < 6 else 0.8)
                i = (y * 16 + x) * 4
                buf[i : i + 4] = bytes(c)
            if abs((x - y)) <= 1 and 8 <= x <= 13:
                c = shade(ender, 0.92 if (x + y) % 2 == 0 else 0.75)
                i = (y * 16 + x) * 4
                buf[i : i + 4] = bytes(c)
            if math.hypot(x - 12.5, y - 12.5) <= 2.2:
                c = shade(gold, 1.1)
                i = (y * 16 + x) * 4
                buf[i : i + 4] = bytes(c)
    write_png(path, 16, 16, buf)


CHARMS = [
    ("charm_haste", "Charm of Haste", "Amuleto de Pressa", (242, 206, 62), "minecraft:golden_pickaxe"),
    ("charm_strength", "Charm of Strength", "Amuleto de Força", (222, 62, 58), "minecraft:blaze_powder"),
    ("charm_resistance", "Charm of Resistance", "Amuleto de Resistência", (112, 156, 224), "minecraft:iron_block"),
    ("charm_regeneration", "Charm of Regeneration", "Amuleto de Regeneração", (236, 98, 168), "minecraft:ghast_tear"),
    ("charm_fire_resistance", "Charm of Fire Resistance", "Amuleto de Resistência ao Fogo", (246, 134, 42), "minecraft:magma_cream"),
    ("charm_night_vision", "Charm of Night Vision", "Amuleto de Visão Noturna", (86, 212, 118), "minecraft:golden_carrot"),
]


def main() -> None:
    en_path = ASSETS / "lang" / "en_us.json"
    pt_path = ASSETS / "lang" / "pt_br.json"
    en = json.loads(en_path.read_text(encoding="utf-8"))
    pt = json.loads(pt_path.read_text(encoding="utf-8"))

    adv_path = DATA / "horizon" / "creative_tab" / "adventure.json"
    adv = json.loads(adv_path.read_text(encoding="utf-8"))

    for item_id, en_name, pt_name, color, reagent in CHARMS:
        full = f"apotheosis:{item_id}"
        en[f"item.apotheosis.{item_id}"] = en_name
        pt[f"item.apotheosis.{item_id}"] = pt_name
        if full not in adv["items"]:
            adv["items"].append(full)

        gen_charm_tex(TEX_ITEM / f"{item_id}.png", color)
        write_json(DATA / "horizon" / "item" / f"{item_id}.json", {
            "template": "minecraft:nether_star",
            "rarity": "rare",
            "max_stack_size": 1,
        })
        write_json(DATA / "recipe" / f"{item_id}.json", {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["BBB", "GRG", "BBB"],
            "key": {
                "B": "minecraft:blaze_powder",
                "G": "apotheosis:gem_dust",
                "R": reagent,
            },
            "result": {"id": full, "count": 1},
        })
        write_json(ASSETS / "models" / "item" / f"{item_id}.json", {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": f"apotheosis:item/{item_id}"},
        })
        write_json(ASSETS / "items" / f"{item_id}.json", {
            "model": {"type": "minecraft:model", "model": f"apotheosis:item/{item_id}"},
        })

    # Ender Lead
    lead = "ender_lead"
    full_lead = f"apotheosis:{lead}"
    en[f"item.apotheosis.{lead}"] = "Ender Lead"
    pt[f"item.apotheosis.{lead}"] = "Laço do End"
    if full_lead not in adv["items"]:
        adv["items"].append(full_lead)

    gen_ender_lead_tex(TEX_ITEM / f"{lead}.png")
    write_json(DATA / "horizon" / "item" / f"{lead}.json", {
        "template": "minecraft:lead",
        "rarity": "uncommon",
        "max_stack_size": 1,
    })
    write_json(DATA / "recipe" / f"{lead}.json", {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": [" E ", "ELE", " G "],
        "key": {
            "E": "minecraft:ender_pearl",
            "L": "minecraft:lead",
            "G": "minecraft:gold_ingot",
        },
        "result": {"id": full_lead, "count": 1},
    })
    write_json(ASSETS / "models" / "item" / f"{lead}.json", {
        "parent": "minecraft:item/generated",
        "textures": {"layer0": f"apotheosis:item/{lead}"},
    })
    write_json(ASSETS / "items" / f"{lead}.json", {
        "model": {"type": "minecraft:model", "model": f"apotheosis:item/{lead}"},
    })

    write_json(adv_path, adv)
    write_json(en_path, en)
    write_json(pt_path, pt)
    print(f"Generated {len(CHARMS)} Potion Charms + Ender Lead.")


if __name__ == "__main__":
    main()
