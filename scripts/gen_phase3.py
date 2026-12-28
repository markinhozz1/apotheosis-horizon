"""Generate Phase 3 (Enchanting) blocks, recipes, models, textures, and lang entries."""

from __future__ import annotations

import json
import math
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent / "mod"
ASSETS = ROOT / "assets" / "apotheosis"
DATA = ROOT / "data" / "apotheosis"
TEX_BLOCK = ASSETS / "textures" / "block"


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


def gen_shelf_textures(
    name: str,
    frame: tuple[int, int, int],
    trim: tuple[int, int, int],
    books: list[tuple[int, int, int]],
) -> None:
    # Side: two rows of colorful books inside themed wood/stone frame
    side = bytearray(16 * 16 * 4)
    for y in range(16):
        for x in range(16):
            if y in (0, 1, 7, 8, 14, 15):
                f = 0.92 + 0.12 * ((x + y) % 2)
                c = shade(trim if y in (1, 14) else frame, f)
            elif x in (0, 15):
                c = shade(frame, 0.72)
            else:
                # Bookshelf cavity
                row = 0 if y < 7 else 1
                book_idx = (x * 3 + row * 5) // 2 % len(books)
                if (x + row) % 3 == 0 and y in (2, 9):
                    c = shade((28, 22, 30), 1.0)  # shadow gap above shorter book
                else:
                    bc = books[book_idx]
                    f = 1.12 if x % 2 == 0 else 0.86
                    if y in (4, 11):
                        c = shade(trim, 1.05)  # book spine band
                    else:
                        c = shade(bc, f)
            i = (y * 16 + x) * 4
            side[i : i + 4] = bytes(c)
    write_png(TEX_BLOCK / f"{name}_side.png", 16, 16, side)

    # Top: themed planks/stone with inlaid trim border
    top = bytearray(16 * 16 * 4)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                c = shade(trim, 0.85 if (x + y) % 2 == 0 else 0.72)
            else:
                f = 0.9 + 0.14 * math.sin(x * 0.8 + y * 0.3)
                c = shade(frame, f)
                if x in (4, 11) and y in (4, 11):
                    c = shade(trim, 1.2)
            i = (y * 16 + x) * 4
            top[i : i + 4] = bytes(c)
    write_png(TEX_BLOCK / f"{name}_top.png", 16, 16, top)


SHELVES = [
    (
        "hellshelf",
        "Hellshelf",
        "Estante Infernal",
        "minecraft:nether_bricks",
        3.0,
        (92, 34, 40),
        (218, 122, 42),
        [(188, 52, 44), (224, 146, 48), (126, 40, 62), (236, 98, 36)],
        ["NNN", "BGB", "NNN"],
        {"N": "minecraft:nether_bricks", "B": "minecraft:book", "G": "minecraft:blaze_rod"},
    ),
    (
        "blazing_hellshelf",
        "Blazing Hellshelf",
        "Estante Infernal Flamejante",
        "minecraft:nether_bricks",
        3.5,
        (112, 38, 28),
        (252, 198, 64),
        [(242, 92, 32), (255, 206, 72), (196, 48, 38), (240, 142, 42)],
        ["RPR", "SHS", "RPR"],
        {"R": "minecraft:blaze_rod", "P": "minecraft:blaze_powder", "S": "minecraft:glowstone_dust", "H": "apotheosis:hellshelf"},
    ),
    (
        "seashelf",
        "Seashelf",
        "Estante Marinha",
        "minecraft:prismarine",
        3.0,
        (46, 118, 114),
        (112, 224, 212),
        [(52, 152, 196), (92, 212, 182), (42, 98, 146), (138, 232, 228)],
        ["PPP", "BCB", "PPP"],
        {"P": "minecraft:prismarine_bricks", "B": "minecraft:book", "C": "minecraft:prismarine_crystals"},
    ),
    (
        "crystal_seashelf",
        "Crystal Seashelf",
        "Estante Marinha Cristalina",
        "minecraft:prismarine",
        3.5,
        (42, 134, 148),
        (168, 246, 255),
        [(82, 198, 242), (156, 240, 255), (56, 128, 198), (118, 226, 206)],
        ["ACA", "CSC", "ACA"],
        {"A": "minecraft:amethyst_shard", "C": "minecraft:prismarine_crystals", "S": "apotheosis:seashelf"},
    ),
    (
        "endshelf",
        "Endshelf",
        "Estante do End",
        "minecraft:end_stone_bricks",
        4.0,
        (194, 198, 142),
        (162, 82, 218),
        [(154, 68, 214), (206, 124, 242), (82, 48, 126), (186, 198, 126)],
        ["EEE", "BPB", "EEE"],
        {"E": "minecraft:end_stone_bricks", "B": "minecraft:book", "P": "minecraft:ender_pearl"},
    ),
    (
        "draconic_endshelf",
        "Draconic Endshelf",
        "Estante Dracônica do End",
        "minecraft:end_stone_bricks",
        5.0,
        (44, 26, 62),
        (228, 92, 255),
        [(198, 56, 238), (242, 142, 255), (96, 36, 148), (248, 198, 86)],
        ["ONO", "SES", "ONO"],
        {"O": "minecraft:crying_obsidian", "N": "minecraft:ender_eye", "S": "apotheosis:arcane_sands", "E": "apotheosis:endshelf"},
    ),
    (
        "melonshelf",
        "Melonshelf",
        "Estante de Melancia",
        "minecraft:oak_planks",
        2.0,
        (92, 148, 52),
        (218, 62, 68),
        [(214, 58, 66), (78, 142, 48), (236, 108, 112), (56, 98, 38)],
        ["MMM", "BGB", "MMM"],
        {"M": "minecraft:melon", "B": "minecraft:book", "G": "minecraft:glistering_melon_slice"},
    ),
    (
        "beeshelf",
        "Beeshelf",
        "Estante de Abelhas",
        "minecraft:oak_planks",
        2.0,
        (214, 158, 46),
        (248, 212, 86),
        [(242, 186, 48), (168, 102, 26), (255, 224, 106), (62, 48, 28)],
        ["HHH", "BMB", "HHH"],
        {"H": "minecraft:honeycomb", "B": "minecraft:book", "M": "minecraft:honey_bottle"},
    ),
]


def main() -> None:
    en_path = ASSETS / "lang" / "en_us.json"
    pt_path = ASSETS / "lang" / "pt_br.json"
    en = json.loads(en_path.read_text(encoding="utf-8"))
    pt = json.loads(pt_path.read_text(encoding="utf-8"))

    ench_items = []
    pickaxe_vals = json.loads((ROOT / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json").read_text(encoding="utf-8"))
    axe_vals = json.loads((ROOT / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json").read_text(encoding="utf-8"))

    for name, en_name, pt_name, sound, hard, frame, trim, books, pattern, key in SHELVES:
        ench_items.append(f"apotheosis:{name}")
        en[f"block.apotheosis.{name}"] = en_name
        pt[f"block.apotheosis.{name}"] = pt_name
        gen_shelf_textures(name, frame, trim, books)

        write_json(DATA / "horizon" / "block" / f"{name}.json", {
            "template": "minecraft:bookshelf",
            "properties": {"hardness": hard, "sounds": sound},
        })
        write_json(DATA / "loot_table" / "blocks" / f"{name}.json", {
            "type": "minecraft:block",
            "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": f"apotheosis:{name}"}], "conditions": [{"condition": "minecraft:survives_explosion"}]}],
        })
        write_json(DATA / "recipe" / f"{name}.json", {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": pattern,
            "key": key,
            "result": {"id": f"apotheosis:{name}", "count": 1},
        })
        write_json(ASSETS / "blockstates" / f"{name}.json", {
            "variants": {"": {"model": f"apotheosis:block/{name}"}},
        })
        write_json(ASSETS / "models" / "block" / f"{name}.json", {
            "parent": "minecraft:block/cube_column",
            "textures": {
                "end": f"apotheosis:block/{name}_top",
                "side": f"apotheosis:block/{name}_side",
            },
        })
        write_json(ASSETS / "models" / "item" / f"{name}.json", {
            "parent": f"apotheosis:block/{name}",
        })
        write_json(ASSETS / "items" / f"{name}.json", {
            "model": {"type": "minecraft:model", "model": f"apotheosis:block/{name}"},
        })
        entry = {"id": f"apotheosis:{name}", "required": False}
        if entry not in pickaxe_vals["values"]:
            pickaxe_vals["values"].append(entry)
        if entry not in axe_vals["values"]:
            axe_vals["values"].append(entry)

    # Library of Alexandria (3D block + menu)
    lib = "library_of_alexandria"
    ench_items.append(f"apotheosis:{lib}")
    en[f"block.apotheosis.{lib}"] = "Library of Alexandria"
    pt[f"block.apotheosis.{lib}"] = "Biblioteca de Alexandria"
    en["itemGroup.apotheosis.enchanting"] = "Apotheosis Enchanting"
    pt["itemGroup.apotheosis.enchanting"] = "Apotheosis Encantamentos"

    gen_shelf_textures(
        lib,
        (56, 36, 74),
        (242, 194, 62),
        [(186, 56, 224), (72, 186, 242), (242, 152, 48), (82, 214, 132)],
    )
    write_json(DATA / "horizon" / "block" / f"{lib}.json", {
        "template": "minecraft:barrel",
        "menu": f"apotheosis:{lib}",
        "properties": {"hardness": 5.0, "sounds": "minecraft:stone", "occludes": False},
    })
    write_json(DATA / "horizon" / "menu" / f"{lib}.json", {"slots": 2, "results": []})
    write_json(DATA / "loot_table" / "blocks" / f"{lib}.json", {
        "type": "minecraft:block",
        "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": f"apotheosis:{lib}"}], "conditions": [{"condition": "minecraft:survives_explosion"}]}],
    })
    write_json(DATA / "recipe" / f"{lib}.json", {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["EDE", "BGB", "OOO"],
        "key": {
            "E": "apotheosis:endshelf",
            "D": "minecraft:diamond_block",
            "B": "minecraft:bookshelf",
            "G": "apotheosis:arcane_sands",
            "O": "minecraft:obsidian",
        },
        "result": {"id": f"apotheosis:{lib}", "count": 1},
    })
    write_json(ASSETS / "blockstates" / f"{lib}.json", {
        "variants": {"": {"model": f"apotheosis:block/{lib}"}},
    })
    write_json(ASSETS / "models" / "block" / f"{lib}.json", {
        "render_type": "cutout",
        "textures": {
            "particle": f"apotheosis:block/{lib}_side",
            "top": f"apotheosis:block/{lib}_top",
            "side": f"apotheosis:block/{lib}_side",
        },
        "elements": [
            {
                "name": "library_body",
                "from": [1, 0, 1],
                "to": [15, 13, 15],
                "faces": {
                    "north": {"uv": [1, 3, 15, 16], "texture": "#side"},
                    "east": {"uv": [1, 3, 15, 16], "texture": "#side"},
                    "south": {"uv": [1, 3, 15, 16], "texture": "#side"},
                    "west": {"uv": [1, 3, 15, 16], "texture": "#side"},
                    "up": {"uv": [1, 1, 15, 15], "texture": "#top"},
                    "down": {"uv": [1, 1, 15, 15], "texture": "#top"},
                },
            },
            {
                "name": "library_lectern_cap",
                "from": [0, 13, 0],
                "to": [16, 15.5, 16],
                "faces": {
                    "north": {"uv": [0, 0, 16, 2], "texture": "#side"},
                    "east": {"uv": [0, 0, 16, 2], "texture": "#side"},
                    "south": {"uv": [0, 0, 16, 2], "texture": "#side"},
                    "west": {"uv": [0, 0, 16, 2], "texture": "#side"},
                    "up": {"uv": [0, 0, 16, 16], "texture": "#top"},
                    "down": {"uv": [0, 0, 16, 16], "texture": "#top"},
                },
            },
        ],
        "display": {
            "gui": {"rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.625, 0.625, 0.625]},
            "ground": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.25, 0.25, 0.25]},
            "fixed": {"rotation": [0, 0, 0], "translation": [0, 0, 0], "scale": [0.5, 0.5, 0.5]},
            "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375]},
            "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
        },
    })
    write_json(ASSETS / "models" / "item" / f"{lib}.json", {"parent": f"apotheosis:block/{lib}"})
    write_json(ASSETS / "items" / f"{lib}.json", {
        "model": {"type": "minecraft:model", "model": f"apotheosis:block/{lib}"},
    })
    entry = {"id": f"apotheosis:{lib}", "required": False}
    if entry not in pickaxe_vals["values"]:
        pickaxe_vals["values"].append(entry)

    write_json(DATA / "horizon" / "creative_tab" / "enchanting.json", {
        "title": "itemGroup.apotheosis.enchanting",
        "icon": "apotheosis:draconic_endshelf",
        "items": ench_items,
    })
    write_json(ROOT / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json", pickaxe_vals)
    write_json(ROOT / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json", axe_vals)
    write_json(en_path, en)
    write_json(pt_path, pt)
    print(f"Generated {len(SHELVES)} shelves + Library of Alexandria assets & data.")


if __name__ == "__main__":
    main()
