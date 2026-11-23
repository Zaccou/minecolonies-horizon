#!/usr/bin/env python3
"""Compare les items enregistres par MineColonies au contenu du port Horizon.

Sources :
  - Java  : /workspace/minecolonies-src/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java
            (appels `registry.register(new ResourceLocation(Constants.MOD_ID, "<id>"), ...)`)
  - Port  : /workspace/port-minecolonies/data/minecolonies/horizon/item/*.json
  - Blocs : /workspace/port-minecolonies/data/minecolonies/horizon/block/*.json

Un bloc declare cree son item par defaut (`Block::default().item = true`, relu par
`horizon-client/src/mod_content.rs` a la ligne « if b.decl.item { items.push(NewItem { … }) ») :
l'id existe alors sans aucun fichier `item/`. Ces ids-la ne sont donc pas manquants, et le
script les rend a part pour que le compte soit vrai dans les deux sens.

Sortie : liste triee des ids manquants + compteurs. Aucune ecriture hors stdout.
"""
import json
import re
import sys
from pathlib import Path

JAVA = Path("/workspace/minecolonies-src/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java")
PORT = Path("/workspace/port-minecolonies/data/minecolonies/horizon")
PORT_ITEMS = PORT / "item"
PORT_BLOCKS = PORT / "block"

# Constantes importees en static : AbstractBlockGate.IRON_GATE / WOODEN_GATE
CONST = {
    "IRON_GATE": "gate_iron",
    "WOODEN_GATE": "gate_wood",
}

CALL = re.compile(r'registry\.register\(\s*new\s+ResourceLocation\(\s*Constants\.MOD_ID\s*,\s*("?[\w.]+"?(?:\s*\+\s*\w+)?)\s*\)')


def java_ids() -> list[str]:
    src = JAVA.read_text(encoding="utf-8")
    out = []
    for m in CALL.finditer(src):
        raw = m.group(1).strip()
        if raw.startswith('"'):
            name = raw.split('"')[1]
        else:
            # identifiant de constante Java
            name = CONST.get(raw, f"__UNRESOLVED__{raw}")
        line = src[: m.start()].count("\n") + 1
        out.append((name, line))
    return out


def block_items() -> dict[str, str]:
    """id d'item -> fichier de bloc qui le declare, pour les blocs qui portent leur item."""
    out = {}
    for p in sorted(PORT_BLOCKS.glob("*.json")):
        decl = json.loads(p.read_text(encoding="utf-8"))
        # `item` absent vaut true ; un bloc sans item nomme `block_item`.
        if decl.get("item", True) and decl.get("block_item") is None:
            out[p.stem] = p.name
    return out


def main() -> int:
    java = java_ids()
    port = sorted(p.stem for p in PORT_ITEMS.glob("*.json"))
    blocks = block_items()

    ids = [n for n, _ in java]
    dup = {n for n in ids if ids.count(n) > 1}

    missing_files = sorted(set(ids) - set(port))
    present = sorted(set(ids) & set(port))
    extra = sorted(set(port) - set(ids))
    via_block = [n for n in missing_files if n in blocks]
    missing = [n for n in missing_files if n not in blocks]

    print(f"# appels registry.register : {len(java)}")
    print(f"# ids uniques en Java      : {len(set(ids))}")
    print(f"# doublons d'enregistrement: {sorted(dup) if dup else 'aucun'}")
    print(f"# fichiers item dans le port: {len(port)}")
    print(f"# portes (Java∩port)       : {len(present)}")
    print(f"# ids Java sans fichier item/: {len(missing_files)}")
    print(f"#   dont item fourni par un bloc (item implicite): {len(via_block)}")
    print(f"# MANQUANTS                : {len(missing)}")
    print(f"# dans le port, absents du Java: {len(extra)}")
    print()
    print("## ids Java avec fichier de port")
    for n in present:
        print(f"OK   {n}")
    print()
    print("## MANQUANTS (id, ligne Java)")
    by_id = {}
    for n, line in java:
        by_id.setdefault(n, []).append(line)
    for n in missing:
        print(f"MISS {n}\tligne {by_id[n][0]}")
    print()
    if via_block:
        print("## ITEM FOURNI PAR LE BLOC (aucun fichier item/, l'id existe quand meme)")
        for n in via_block:
            print(f"BLOCK {n}\tligne {by_id[n][0]}\tvia block/{blocks[n]}")
        print()
    if extra:
        print("## presents dans le port mais pas dans l'initialiseur")
        for n in extra:
            print(f"EXTRA {n}")

    if "--json" in sys.argv:
        json.dump(
            {
                "java_calls": len(java),
                "java_unique": len(set(ids)),
                "port_files": len(port),
                "present": present,
                "missing": missing,
                "missing_files_only": missing_files,
                "provided_by_block": via_block,
                "extra": extra,
            },
            sys.stdout,
            indent=2,
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
