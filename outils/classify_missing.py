#!/usr/bin/env python3
"""Pour chaque item manquant, rend l'id, la ligne Java de l'enregistrement,
la classe Java instanciee et les methodes qu'elle surcharge (avec leur ligne).

Sert de preuve pour ITEMS_RESTE.md et ITEMS_LOT2.md : rien n'est devine, tout est lu.
Deux marqueurs a ne pas confondre : `-` = la classe est dans les sources du mod et ne
surcharge RIEN ; `classe hors source` = la classe vient de Forge, donc ses surcharges
n'existent pas dans ce depot et sont illisibles ici (c'est le cas des 18 oeufs).
"""
import re
import sys
from pathlib import Path

JAVA = Path("/workspace/minecolonies-src/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java")
SRC = Path("/workspace/minecolonies-src/src/main/java/com/minecolonies")
PORT_ITEMS = Path("/workspace/port-minecolonies/data/minecolonies/horizon/item")

FIELD_CLASS = re.compile(r"ModItems\.(\w+)\s*=\s*new\s+([\w.]+)\(")
REG = re.compile(r'registry\.register\(\s*new\s+ResourceLocation\(\s*Constants\.MOD_ID\s*,\s*("[\w.]+"|\w+)\s*\)\s*,\s*([^;]+?)\)\s*;', re.S)
CONST = {"IRON_GATE": "gate_iron", "WOODEN_GATE": "gate_wood"}


def java_src() -> str:
    return JAVA.read_text(encoding="utf-8")


def fields(src: str) -> dict[str, str]:
    return {m.group(1): m.group(2) for m in FIELD_CLASS.finditer(src)}


def registers(src: str) -> list[tuple[str, str, int]]:
    out = []
    for m in REG.finditer(src):
        raw = m.group(1)
        name = raw.split('"')[1] if raw.startswith('"') else CONST.get(raw, raw)
        arg = m.group(2).strip()
        line = src[: m.start()].count("\n") + 1
        out.append((name, arg, line))
    return out


def find_class(name: str) -> Path | None:
    hits = list(SRC.rglob(f"{name}.java"))
    return hits[0] if hits else None


def overrides(path: Path) -> list[tuple[int, str]]:
    """Les @Override suivis de la signature, avec le numero de ligne du @Override."""
    lines = path.read_text(encoding="utf-8").splitlines()
    out = []
    for i, line in enumerate(lines):
        if line.strip() == "@Override":
            # signature = premiere ligne non vide qui suit, en sautant les annotations
            j = i + 1
            while j < len(lines) and (not lines[j].strip() or lines[j].strip().startswith("@")):
                j += 1
            if j < len(lines):
                out.append((i + 1, lines[j].strip()))
    return out


def main() -> int:
    src = java_src()
    f = fields(src)
    port = {p.stem for p in PORT_ITEMS.glob("*.json")}
    print(f"{'id':28} {'ligne':>5}  {'classe':34} surcharges")
    for name, arg, line in registers(src):
        if name in port:
            continue
        cls = None
        m = re.fullmatch(r"ModItems\.(\w+)", arg)
        if m:
            cls = f.get(m.group(1))
        else:
            m = re.match(r"new\s+([\w.]+)\(", arg)
            if m:
                cls = m.group(1)
        if cls is None:
            print(f"{name:28} {line:5}  ??? {arg[:40]}")
            continue
        path = find_class(cls)
        if path is None:
            # Classe fournie par Forge : elle n'est pas dans les sources du mod, donc
            # `overrides` ne peut rien lire. On rend ce qui est mesurable : l'entite que
            # l'item fait apparaitre, lue dans l'argument de l'enregistrement.
            ent = re.search(r"ModEntities\.(\w+)", arg)
            why = f"classe hors source; entite={ent.group(1)}" if ent else "classe hors source"
            print(f"{name:28} {line:5}  {cls:34} {why}")
            continue
        ov = overrides(path)
        shown = "; ".join(f"{ln}:{sig.split('(')[0].split()[-1]}" for ln, sig in ov) or "-"
        print(f"{name:28} {line:5}  {cls:34} {shown}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
