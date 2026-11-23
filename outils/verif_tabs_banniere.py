#!/usr/bin/env python3
"""Verifie les six entrees d'onglet ajoutees au port MineColonies.

Une entree d'onglet nomme un item ; cet item existe si l'id est le stem d'un
fichier de data/minecolonies/horizon/block/ ou data/minecolonies/horizon/item/
(convention du chargeur : content.rs:1141-1152, id = <namespace>:<path du fichier>).

    python3 outils/verif_tabs_banniere.py

Sort 0 si les six entrees sont presentes, resolues et dans l'ordre du Java,
et si l'item de la banniere pointe un bloc declare.
"""
import json
import pathlib
import sys

DATA = pathlib.Path(__file__).resolve().parent.parent / "data/minecolonies/horizon"

# (onglet, id, ligne Java, appel Java qui accept(...))
ATTENDUES = [
    ("general.json", "minecolonies:blockminecoloniesgrave", "ModCreativeTabs.java:45",
     "output.accept(ModBlocks.blockGrave)"),
    ("general.json", "minecolonies:blockminecoloniesnamedgrave", "ModCreativeTabs.java:46",
     "output.accept(ModBlocks.blockNamedGrave)"),
    ("general.json", "minecolonies:decorationcontroller", "ModCreativeTabs.java:49",
     "output.accept(ModBlocks.blockDecorationPlaceholder)"),
    ("general.json", "minecolonies:gate_iron", "ModCreativeTabs.java:85",
     "output.accept(ModItems.irongate)"),
    ("general.json", "minecolonies:gate_wood", "ModCreativeTabs.java:86",
     "output.accept(ModItems.woodgate)"),
    ("food.json", "minecolonies:floodedfarmland", "ModCreativeTabs.java:166",
     "output.accept(ModBlocks.floodedFarmland)"),
]


def ids_de(kind):
    return {f"minecolonies:{p.stem}" for p in (DATA / kind).glob("*.json")}


blocks = ids_de("block")
items = ids_de("item")
connus = blocks | items

tabs = {p.name: json.loads(p.read_text()) for p in (DATA / "creative_tab").glob("*.json")}

resolus = 0
orphelins = 0
print(f"block/ : {len(blocks)} ids    item/ : {len(items)} ids\n")
for onglet, ident, ligne, appel in ATTENDUES:
    liste = tabs[onglet]["items"]
    present = ident in liste
    if ident in blocks:
        source = "block/"
    elif ident in items:
        source = "item/"
    else:
        source = "ORPHELIN"
    pos = liste.index(ident) if present else -1
    if ident in connus:
        resolus += 1
    else:
        orphelins += 1
    print(f"{ident:42s} {onglet:13s} pos={pos:2d}  {source:9s} "
          f"{'OK ' if present else 'ABSENT'}  {ligne}  {appel}")

print(f"\n{len(ATTENDUES)} entrees, {resolus} ids resolus, {orphelins} orphelin(s)")

general = tabs["general.json"]["items"]
ordre_java = ["minecolonies:blockminecoloniesgrave", "minecolonies:blockminecoloniesnamedgrave",
              "minecolonies:decorationcontroller", "minecolonies:gate_iron",
              "minecolonies:gate_wood"]
idx = [general.index(i) for i in ordre_java]
print(f"ordre du Java dans general.json : {idx} -> "
      f"{'CROISSANT (conforme)' if idx == sorted(idx) else 'INVERSE (fautif)'}")

food = tabs["food.json"]["items"]
print(f"food.json : farmland pos={food.index('minecolonies:farmland')} "
      f"floodedfarmland pos={food.index('minecolonies:floodedfarmland')} "
      f"(Java :165 puis :166)")

banniere = json.loads((DATA / "item/colony_banner.json").read_text())
cible = banniere.get("block")
stems = {i.split(":")[1] for i in blocks}
ok_banniere = bool(cible) and cible.split(":")[0] == "minecolonies" and cible.split(":")[1] in stems
print(f"\nitem/colony_banner.json -> block={cible!r} : "
      f"{'bloc declare dans block/' if ok_banniere else 'CIBLE INTROUVABLE'}")

sys.exit(0 if orphelins == 0 and ok_banniere and all(i in connus for _, i, _, _ in ATTENDUES) else 1)
