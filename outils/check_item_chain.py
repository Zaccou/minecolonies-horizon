#!/usr/bin/env python3
"""Verifie la chaine declaration -> modele d'item -> modele -> texture, pour chaque item declare.

Un item est declare de deux facons dans ce port :
  - un fichier `data/minecolonies/horizon/item/<id>.json` ;
  - ou un bloc qui porte son item (`Block::default().item = true`) : l'id existe alors sans
    fichier `item/`, et c'est ce que fait `horizon-client/src/mod_content.rs` (« if b.decl.item
    { items.push(NewItem { … }) »). Les portes `gate_iron` / `gate_wood` sont dans ce cas.

Pour chaque item declare :
  - `assets/minecolonies/items/<id>.json` doit exister et nommer un modele ;
  - le modele (`assets/minecolonies/models/<chemin>.json`) doit exister, et sa chaine de
    `parent` est suivie tant qu'elle reste dans le namespace du mod ;
  - chaque texture du namespace `minecolonies` doit resoudre vers un PNG du port. Une texture
    sans namespace vaut `minecraft:` (regle de Minecraft), donc fournie par le jeu : comptee,
    pas exigee du port.

Code de sortie : 0 si aucune chaine n'est cassee, 1 sinon.
"""
import json
import sys
from pathlib import Path

ROOT = Path("/workspace/port-minecolonies")
ITEMS = ROOT / "data/minecolonies/horizon/item"
BLOCKS = ROOT / "data/minecolonies/horizon/block"
ASSETS = ROOT / "assets/minecolonies"
ITEM_ASSETS = ASSETS / "items"
MODELS = ASSETS / "models"
TEXTURES = ASSETS / "textures"

MAX_PARENT = 16


def split_ref(name: str) -> tuple[str, str]:
    """`minecolonies:item/tofu` -> (minecolonies, item/tofu) ; sans namespace = minecraft."""
    return tuple(name.split(":", 1)) if ":" in name else ("minecraft", name)  # type: ignore[return-value]


def declared() -> list[tuple[str, str]]:
    """(id, origine) pour chaque item declare du port.

    Les fichiers `item/` par construction, plus les items qu'un bloc porte ET que
    l'initialiseur Java enregistre (les deux portes). Les autres items de bloc (les 84
    batiments) ne sont pas enregistres par `ModItemsInitializer` : ils ne font pas partie
    du compte des 148 items, et leur chaine appartient au lot des blocs.
    """
    from compare_items import java_ids  # meme dossier, meme mesure

    java = {name for name, _ in java_ids()}
    out = [(p.stem, "item") for p in ITEMS.glob("*.json")]
    for p in BLOCKS.glob("*.json"):
        decl = json.loads(p.read_text(encoding="utf-8"))
        if decl.get("item", True) and decl.get("block_item") is None and p.stem in java:
            out.append((p.stem, f"bloc {p.stem}"))
    return sorted(out)


def chain(item: str) -> tuple[list[str], list[str], list[str]]:
    """(problemes, textures du mod, textures vanilla) pour un item declare."""
    problems: list[str] = []
    mod_textures: list[str] = []
    vanilla: list[str] = []

    decl_path = ITEM_ASSETS / f"{item}.json"
    if not decl_path.exists():
        return [f"pas de assets/minecolonies/items/{item}.json"], [], []
    try:
        model_ref = json.loads(decl_path.read_text(encoding="utf-8"))["model"]["model"]
    except Exception as e:  # noqa: BLE001
        return [f"items/{item}.json illisible: {e}"], [], []

    seen = 0
    while model_ref and seen < MAX_PARENT:
        seen += 1
        ns, path = split_ref(model_ref)
        if ns != "minecolonies":
            return problems, mod_textures, vanilla  # parent vanilla : rien a verifier
        mpath = MODELS / f"{path}.json"
        if not mpath.exists():
            problems.append(f"pas de modele {mpath.relative_to(ROOT)}")
            return problems, mod_textures, vanilla
        try:
            model = json.loads(mpath.read_text(encoding="utf-8"))
        except Exception as e:  # noqa: BLE001
            problems.append(f"{mpath.relative_to(ROOT)} illisible: {e}")
            return problems, mod_textures, vanilla
        for slot, tex in model.get("textures", {}).items():
            if tex.startswith("#"):
                continue
            tns, tpath = split_ref(tex)
            if tns == "minecraft":
                vanilla.append(f"{slot}={tex}")
            elif not (TEXTURES / f"{tpath}.png").exists():
                problems.append(f"texture absente: {slot}={tex}")
            else:
                mod_textures.append(f"{slot}={tex}")
        model_ref = model.get("parent", "")
    if seen >= MAX_PARENT:
        problems.append("chaine de `parent` trop longue")
    return problems, mod_textures, vanilla


def main() -> int:
    items = declared()
    ok, broken, vanilla_total = [], [], 0
    for item, origin in items:
        problems, _mods, vanilla = chain(item)
        vanilla_total += len(vanilla)
        if problems:
            broken.append((item, origin, problems))
        else:
            ok.append(item)

    for item, origin, problems in broken:
        print(f"KO   {item:26} [{origin}] " + "; ".join(problems))
    print()
    print(f"# items declares      : {len(items)}")
    print(f"# chaine complete     : {len(ok)}")
    print(f"# chaine cassee       : {len(broken)}")
    print(f"# textures vanilla utilisees (fournies par le jeu): {vanilla_total}")
    return 1 if broken else 0


if __name__ == "__main__":
    sys.exit(main())
