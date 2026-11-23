#!/usr/bin/env python3
"""Porte les recettes de MineColonies du format 1.20/1.21.1 au format lu par Horizon 26.3.

Source : minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/recipes/
Sortie : data/minecolonies/recipe/                       (les recettes chargeables)
         recettes-custom/                                (les types maison, mis de côté)
         MANQUANTS.md                                    (ce que les recettes réclament et qu'on n'a pas)

Trois différences seulement, entre les deux formats, et elles sont dans le code d'Horizon :

1. Le dossier s'appelle `recipe` au singulier
   (crates/horizon-client/src/crafting/mod_kinds.rs:19-22).
2. Un `result` nomme son item `id` et non `item` : `{"id": …}`, ou une chaîne nue
   (`crates/horizon-world/src/loot.rs:459-470` : « None … such as the `item` key of older
   versions » ; `horizon-port-pack/src/carry.rs:71-76`).
3. Un ingrédient s'écrit `"id"`, `"#tag"` ou `["id", …]`, jamais `{"item": …}` ni `{"tag": …}`
   (`horizon-port-pack/src/carry.rs:282-313`, `crates/horizon-mod-vocab/src/__private/
   ingredient_parser.rs:143-152`).

S'y ajoute un seul renommage d'id, celui de la vanille : `minecraft:chain` est devenue
`minecraft:iron_chain` (`carry.rs:351-355`, test `renames_ids_vanilla_renamed`) — quatre recettes
de cotte de mailles la nommaient.

Tout le reste est recopié à l'identique : `category`, `group`, `show_notification`, `count`,
`experience`, `cookingtime`, `pattern`, les identifiants d'items, le namespace.

Un type de recette que le moteur ne connaît pas est **fatal** : `Recipes::from_resolved` refuse
toute la table (`crafting.rs:1622-1632`, message « unregistered recipe serializer » construit par
`crafting/mod_kinds.rs:24-43`). `minecolonies:composting` et `minecolonies:zero_waste` ne sont
enregistrés par personne ici — les enregistrer demande d'implémenter un `CraftingRecipeHandler`
en Rust. Ces fichiers partent donc dans `recettes-custom/`, intacts, et ne sont pas chargés.
"""

import json
import shutil
import sys
from collections import Counter
from pathlib import Path

RACINE = Path(__file__).resolve().parent
# Les sources Java sont le dossier voisin du dépôt du port, sur l'hôte comme dans le conteneur
# où les deux sont montés côte à côte (`~/opencode-server/workspace/`).
SOURCE = RACINE.parent / (
    "minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/recipes"
)
SORTIE = RACINE / "data/minecolonies/recipe"
PARKING = RACINE / "recettes-custom"

# Les types que le moteur sait lire (VANILLA_RECIPE_SERIALIZERS, crafting.rs:1216-1239).
TYPES_VANILLE = {
    "minecraft:crafting_shaped",
    "minecraft:crafting_shapeless",
    "minecraft:smelting",
    "minecraft:smoking",
    "minecraft:blasting",
    "minecraft:campfire_cooking",
}

# Un id que la vanille a renommé après 1.21.1 : un fichier de données qui nomme l'ancien ne charge
# pas (`horizon-port-pack/src/carry.rs:351-355`, « a data file naming the old id fails to load in
# 26.3: a recipe, a loot entry ») ; son test `renames_ids_vanilla_renamed` le montre sur une recette.
IDS_RENOMMES = {"minecraft:chain": "minecraft:iron_chain"}


def erreur(fichier: str, message: str) -> None:
    """Abandonne : une forme d'ingrédient inconnue se voit, elle ne se devine pas."""
    raise SystemExit(f"{fichier}: {message}")


def renommer(id_item: str) -> str:
    """L'id d'un item que la vanille a renommé depuis 1.21.1, sinon tel quel."""
    return IDS_RENOMMES.get(id_item, id_item)


def ingredient(v, fichier: str):
    """Un ingrédient 1.21.1 (`{"item": id}`, `{"tag": t}`, ou une liste) en forme 26.3."""
    if isinstance(v, str):
        return renommer(v)
    if isinstance(v, dict):
        if set(v) == {"item"} and isinstance(v["item"], str):
            return renommer(v["item"])
        if set(v) == {"tag"} and isinstance(v["tag"], str):
            return "#" + v["tag"]
        erreur(fichier, f"ingrédient d'une forme inattendue : {json.dumps(v, sort_keys=True)}")
    if isinstance(v, list):
        return [ingredient(x, fichier) for x in v]
    erreur(fichier, f"ingrédient qui n'est ni objet, ni chaîne, ni liste : {v!r}")


def resultat(v, fichier: str):
    """Un `result` en forme 26.3 : la chaîne nue reste, l'objet passe de `item` à `id`."""
    if isinstance(v, str):
        return renommer(v)
    if isinstance(v, dict):
        if "item" not in v:
            return v
        out = {}
        for cle, valeur in v.items():
            if cle == "item":
                out["id"] = renommer(valeur)
            else:
                out[cle] = valeur
        return out
    erreur(fichier, f"résultat d'une forme inattendue : {v!r}")


def convertir(recette: dict, fichier: str) -> dict:
    """La recette entière, touches minimales, ordre des clés conservé."""
    out = {}
    for cle, valeur in recette.items():
        if cle == "key":
            out[cle] = {c: ingredient(v, fichier) for c, v in valeur.items()}
        elif cle == "ingredients":
            out[cle] = [ingredient(x, fichier) for x in valeur]
        elif cle == "ingredient":
            out[cle] = ingredient(valeur, fichier)
        elif cle == "result":
            out[cle] = resultat(valeur, fichier)
        else:
            out[cle] = valeur
    return out


def ids_references(recette: dict) -> tuple[set, set, set]:
    """(items, tags, autres namespaces) qu'une recette nomme, custom comprise."""
    items, tags, autres = set(), set(), set()

    def une_chaine(v: str) -> None:
        if v.startswith("#"):
            tags.add(v[1:])
            return
        namespace = v.partition(":")[0]
        if not namespace or ":" not in v:
            return
        # La vanille n'est pas un mod tiers : seuls les namespaces étrangers sont « autres ».
        if namespace == "minecolonies":
            items.add(v)
        elif namespace != "minecraft":
            autres.add(v)

    def un(v) -> None:
        if isinstance(v, str):
            une_chaine(v)
        elif isinstance(v, dict):
            # `{"tag": t}` ne nomme que le tag ; `{"item": id}` que l'item. Tout le reste est un
            # décor de type maison (`{"type": "minecolonies:food", "min-saturation": 0.5}`), dont
            # le `type` n'est pas un item.
            if isinstance(v.get("tag"), str):
                tags.add(v["tag"])
            elif isinstance(v.get("item"), str):
                une_chaine(v["item"])
            else:
                for cle, x in v.items():
                    if cle != "type":
                        un(x)
        elif isinstance(v, list):
            for x in v:
                un(x)

    for cle in ("key", "ingredients", "ingredient", "result", "input"):
        if cle in recette:
            un(recette[cle])
    return items, tags, autres


def main() -> int:
    if not SOURCE.is_dir():
        raise SystemExit(f"source absente : {SOURCE}")

    SORTIE.mkdir(parents=True, exist_ok=True)
    PARKING.mkdir(parents=True, exist_ok=True)
    for vieux in SORTIE.glob("*.json"):
        vieux.unlink()
    for vieux in PARKING.glob("*.json"):
        vieux.unlink()

    par_type = Counter()
    gardees, parquees = [], []
    items, tags, autres = set(), set(), set()

    for fichier in sorted(SOURCE.glob("*.json")):
        recette = json.loads(fichier.read_text(encoding="utf-8"))
        typ = recette.get("type")
        if not isinstance(typ, str):
            erreur(fichier.name, "recette sans `type`")

        par_type[typ] += 1
        i, t, a = ids_references(recette)
        items |= i
        tags |= t
        autres |= a

        if typ in TYPES_VANILLE:
            texte = json.dumps(convertir(recette, fichier.name), indent=2, ensure_ascii=False)
            (SORTIE / fichier.name).write_text(texte + "\n", encoding="utf-8")
            gardees.append(fichier.name)
        else:
            shutil.copyfile(fichier, PARKING / fichier.name)
            parquees.append((fichier.name, typ))

    ecrire_manquants(sorted(items), sorted(tags), sorted(autres), parquees, par_type)

    total = sum(par_type.values())
    print(f"{total} recettes lues dans la source")
    for typ, n in par_type.most_common():
        print(f"  {n:4d}  {typ}")
    print(f"{len(gardees)} portées dans {SORTIE.relative_to(RACINE)}/")
    print(f"{len(parquees)} mises de côté dans {PARKING.relative_to(RACINE)}/ (serialiseur absent)")
    return 0


def ecrire_manquants(items, tags, autres, parquees, par_type) -> None:
    """Ce que les recettes réclament et que le port ne fournit pas encore."""
    presents = set()
    for f in (RACINE / "data/minecolonies/horizon/item").glob("*.json"):
        presents.add(f"minecolonies:{f.stem}")
    # Un bloc déclaré sans `"item": false` porte son item ; les trois blocs du port en ont un.
    for f in (RACINE / "data/minecolonies/horizon/block").glob("*.json"):
        d = json.loads(f.read_text(encoding="utf-8"))
        if d.get("item") is not False:
            presents.add(f"minecolonies:{f.stem}")

    absents = [i for i in items if i not in presents]
    tags_presents = set()
    for dossier in ("data/minecolonies/tags/item", "data/minecolonies/tags/items",
                    "data/minecraft/tags/item", "data/minecraft/tags/items"):
        for f in (RACINE / dossier).rglob("*.json"):
            namespace = dossier.split("/")[1]
            chemin = str(f.relative_to(RACINE / dossier))[:-5]
            tags_presents.add(f"{namespace}:{chemin}")

    lignes = [
        "# MANQUANTS — ce que les recettes réclament et que le port n'a pas encore",
        "",
        "Écrit par `convertir_recettes.py`, qui relit les recettes portées. **Ne pas éditer à la",
        "main** : relancer le script. Les recettes sont conservées telles quelles même quand un id",
        "manque — Horizon ne refuse pas une recette pour un item qu'il ne connaît pas, il la garde",
        "et elle ne produit rien de plaçable ; un **type** de recette inconnu, lui, est fatal, donc",
        "les types maison ne sont pas dans `data/minecolonies/recipe/` (voir plus bas).",
        "",
        "## Items `minecolonies:` cités par une recette et absents du port",
        "",
        f"{len(absents)} items sur {len(items)} cités.",
        "",
    ]
    if absents:
        lignes += [f"- `{i}`" for i in absents]
    else:
        lignes.append("Aucun.")
    lignes += [
        "",
        "## Tags absents du port",
        "",
        "Un ingrédient `#tag` que rien ne définit ne résout aucun item : la recette ne se place pas.",
        "Les tags `minecraft:` sont ceux de la vanille, Horizon les charge avec elle.",
        "",
    ]
    tags_absents = [
        t for t in tags
        if not t.startswith("minecraft:") and t not in tags_presents
    ]
    if tags_absents:
        lignes += [f"- `#{t}`" for t in tags_absents]
        if any(t.startswith("forge:") for t in tags_absents):
            lignes += [
                "",
                "`forge:` est le namespace de tags de Forge ; Horizon 26.3 n'en définit aucun (ses",
                "conventions sont en `c:`). Ces recettes demandent un tag `c:` équivalent, ou un tag",
                "`forge:` fourni par une autre source — sinon elles restent impossibles à placer.",
            ]
    else:
        lignes.append("Aucun.")
    lignes += [""]

    if autres:
        lignes += [
            "## Items d'un autre mod (hors périmètre du port)",
            "",
            "Ces recettes nomment l'item d'un autre mod, en ingrédient ou en résultat : elles n'ont de",
            "sens qu'avec lui installé.",
            "",
            *[f"- `{i}`" for i in autres],
            "",
        ]

    if parquees:
        lignes += [
            "## Recettes mises de côté : type de recette non enregistré",
            "",
            "`Recipes::from_resolved` (`crates/horizon-client/src/crafting.rs:1622-1632`) refuse **toute",
            "la table de recettes** dès qu'un fichier nomme un serialiseur que personne n'a enregistré",
            "(`crafting/mod_kinds.rs:24-43`) : un seul de ces fichiers ferait donc échouer le chargement",
            "de l'ensemble.",
            "",
            "Ils sont recopiés **intacts** dans `recettes-custom/`, hors du dossier que le moteur lit.",
            "Les charger demande d'implémenter leur `CraftingRecipeHandler` en Rust, puis de les",
            "déplacer dans `data/minecolonies/recipe/`.",
            "",
            *[f"- `{nom}` — type `{typ}`" for nom, typ in parquees],
            "",
        ]

    lignes += [
        "## Ce qui n'est pas dans cette tranche",
        "",
        "- `data/minecolonies/crafterrecipes/` (source : 2 gabarits `recipe-template`, `lumberjack/`) :",
        "  les recettes des **colons artisan**, un système propre à MineColonies, pas des recettes",
        "  vanilla. Elles ne se chargent pas comme des recettes.",
        "",
        "## Ce qui a été porté, par type",
        "",
        "| type | recettes |",
        "|---|---:|",
    ]
    portees = [(t, n) for t, n in par_type.most_common() if t in TYPES_VANILLE]
    lignes += [f"| `{t}` | {n} |" for t, n in portees]
    lignes += [f"| **total** | **{sum(n for _, n in portees)}** |", ""]

    (RACINE / "MANQUANTS.md").write_text("\n".join(lignes), encoding="utf-8")


if __name__ == "__main__":
    sys.exit(main())
