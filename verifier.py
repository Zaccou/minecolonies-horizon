#!/usr/bin/env python3
"""Relit les tables de butin et les tags portés et vérifie qu'ils sont utilisables.

    python3 verifier.py                # depuis la racine du port
    python3 verifier.py --root .       # équivalent explicite
    python3 verifier.py --strict       # un avertissement devient une erreur
    python3 verifier.py --quiet        # n'imprime que les problèmes
    python3 verifier.py --vanilla ids.json   # liste d'ids vanilla (blocs+items) à
                                             # croiser ; sans elle, les ids
                                             # `minecraft:` ne sont pas croisés

Deux familles de fichiers sont relues :

* `data/<ns>/loot_table/**` — ce que lâche un bloc quand on le casse ;
* `data/<ns>/tags/**` — les tags de bloc, d'entité et de biome.

Les contrôles ne sont pas une validation de schéma vanilla : ils suivent ce que le
moteur lit vraiment (`crates/horizon-items/src/items.rs` pour le butin de bloc,
`crates/horizon-world/src/tag_layers.rs` pour les tags). C'est volontaire : plusieurs
blessures de portage sont **silencieuses**, et c'est exactement ce qu'on veut attraper
ici — une condition écrite à la vanilla, un `rolls` absent, un dossier au nom 1.20.

Sortie : 0 si aucun problème bloquant, 1 sinon.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

# --- ce que le moteur sait lire ------------------------------------------------------

# Entrées de pool acceptées par l'évaluateur de butin de bloc. Toute autre valeur
# fait échouer l'entrée en silence (`expand` -> false) : le bloc ne lâche rien.
ITEM_ENTRY_TYPES = {
    "minecraft:item",
    "minecraft:alternatives",
    "minecraft:group",
    "minecraft:sequence",
    "minecraft:empty",
    "minecraft:loot_table",
    "minecraft:dynamic",
}
COMPOSITE_ENTRY_TYPES = {
    "minecraft:alternatives",
    "minecraft:group",
    "minecraft:sequence",
}
# Types acceptés, mais qui ne produisent rien pour un bloc : `minecraft:tag` n'est
# développé que par l'évaluateur des coffres et des entités.
UNREAD_ENTRY_TYPES = {"minecraft:tag"}

CONDITION_TYPES = {
    "minecraft:survives_explosion",
    "minecraft:tool/can_silk_touch",
    "minecraft:tool/can_shear",
    "minecraft:inverted",
    "minecraft:any_of",
    "minecraft:all_of",
    "minecraft:random_chance",
    "minecraft:table_bonus",
    "minecraft:match_block",
    "minecraft:block_state_property",
    "minecraft:match_tool",
    "minecraft:killed_by_player",
    "minecraft:random_chance_with_enchanted_bonus",
    "minecraft:entity_properties",
    "minecraft:damage_source_properties",
    "minecraft:location_check",
}
CONDITION_WRAPPER_TYPES = {"minecraft:inverted", "minecraft:any_of", "minecraft:all_of"}
NEOFORGE_CONDITION_TYPES = {
    "neoforge:loot_table_id",
    "neoforge:can_item_perform_ability",
}

# Fonctions que l'évaluateur exécute. Les autres sont traversées sans effet.
FUNCTION_TYPES = {
    "minecraft:set_count",
    "minecraft:set_damage",
    "minecraft:apply_bonus",
    "minecraft:enchanted_count_increase",
    "minecraft:copy_state",
    "minecraft:explosion_decay",
    "minecraft:set_potion",
    "minecraft:enchant_with_levels",
    "minecraft:enchant_randomly",
    "minecraft:limit_count",
    "minecraft:set_name",
    "minecraft:set_components",
    "minecraft:sequence",
}

# Dossiers de registre que 26.3 lit sous `tags/`. Les noms au pluriel (`blocks`,
# `items`, `entity_types`), encore courants en 1.20, ne sont jamais lus.
TAG_FOLDERS = {
    "block",
    "item",
    "entity_type",
    "fluid",
    "game_event",
    "damage_type",
    "banner_pattern",
    "instrument",
    "enchantment",
    "worldgen/biome",
    "worldgen/carver",
    "worldgen/structure",
}
PLURAL_FOLDERS = {"blocks", "items", "entity_types", "fluids", "loot_tables"}

# Namespaces qu'un mod de contenu peut écrire hors de ses propres namespaces :
# les tags vanilla et les tags de convention, rien d'autre.
SHARED_NAMESPACES = {"minecraft", "c"}

ID_RE = re.compile(r"^[a-z0-9_.-]+:[a-z0-9_./-]+$")
PATH_PART_RE = re.compile(r"^[a-z0-9_.-]+$")


class Report:
    def __init__(self) -> None:
        self.errors: list[str] = []
        self.warnings: list[str] = []

    def error(self, where: str, message: str) -> None:
        self.errors.append(f"{where}: {message}")

    def warn(self, where: str, message: str) -> None:
        self.warnings.append(f"{where}: {message}")


def load_json(path: Path, report: Report, label: str | None = None) -> object | None:
    name = label or str(path)
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        report.error(name, f"illisible ({error})")
        return None
    try:
        return json.loads(text)
    except json.JSONDecodeError as error:
        report.error(name, f"JSON invalide (ligne {error.lineno}, colonne {error.colno}) : {error.msg}")
        return None


def manifest_namespaces(root: Path, report: Report) -> set[str]:
    """`id` et `namespaces` de horizon-mod.toml : les namespaces que le mod possède."""
    manifest = root / "horizon-mod.toml"
    if not manifest.is_file():
        report.warn(str(manifest), "absente : les namespaces ne peuvent pas être vérifiés")
        return set()
    try:
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        report.error(str(manifest), f"TOML illisible ({error})")
        return set()
    namespaces = {str(n) for n in data.get("namespaces", [])}
    if isinstance(mod_id := data.get("id"), str):
        namespaces.add(mod_id)
    return namespaces


def declared(root: Path, kind: str) -> set[str]:
    """Les blocs (ou items) que le port déclare : `data/<ns>/horizon/<kind>/<name>.json`."""
    names: set[str] = set()
    for directory in (root / "data").glob("*/horizon/" + kind):
        if directory.is_dir():
            names.update(p.stem for p in directory.glob("*.json"))
    return names


def check_path_parts(path: Path, root: Path, report: Report) -> bool:
    """`check_path` du moteur : des parties en `[a-z0-9_.-]`, jamais `.` ni `..`."""
    try:
        relative = path.relative_to(root).as_posix()
    except ValueError:
        report.error(str(path), "hors de la racine")
        return False
    parts = relative.split("/")
    if parts[0] not in {"assets", "data"}:
        return False
    for part in parts[1:]:
        if not PATH_PART_RE.match(part):
            report.error(relative, f"partie de chemin refusée par le moteur : {part!r}")
            return False
    return True


def check_id(where: str, ident: object, report: Report, *, allow_tag: bool = False) -> str | None:
    """Rend l'identifiant tel qu'il est écrit (`#` compris quand il désigne un tag)."""
    if not isinstance(ident, str):
        report.error(where, f"identifiant attendu (chaîne), trouvé {type(ident).__name__}")
        return None
    name = ident[1:] if allow_tag and ident.startswith("#") else ident
    if not ID_RE.match(name):
        report.error(where, f"identifiant mal formé : {ident!r} (attendu namespace:chemin)")
        return None
    return ident if allow_tag else name


# --- tables de butin ----------------------------------------------------------------


def check_condition(where: str, cond: object, report: Report) -> None:
    if isinstance(cond, list):
        for index, entry in enumerate(cond):
            check_condition(f"{where}[{index}]", entry, report)
        return
    if isinstance(cond, str):
        # Une condition nommée par référence (`predicates` du paquet de données).
        check_id(where, cond, report)
        return
    if not isinstance(cond, dict):
        report.error(where, f"condition attendue (objet), trouvé {type(cond).__name__}")
        return
    kind = cond.get("type")
    if kind is None:
        if "condition" in cond:
            report.error(
                where,
                "la condition porte la clé `condition` : c'est la forme que le datagen vanilla "
                "écrit, mais le moteur lit `type` — la condition vaudrait faux et le pool "
                "serait sauté sans rien dire ; écrire {\"type\": ...}",
            )
        else:
            report.error(where, "condition sans `type` : le moteur la lit comme inconnue (faux)")
        return
    if not isinstance(kind, str):
        report.error(where, "`type` de condition n'est pas une chaîne")
        return
    if kind in CONDITION_WRAPPER_TYPES:
        field = "term" if kind == "minecraft:inverted" else "terms"
        terms = cond.get(field)
        if terms is None:
            report.error(where, f"{kind} sans `{field}`")
        else:
            check_condition(f"{where}.{field}", terms, report)
        return
    if kind in CONDITION_TYPES or kind in NEOFORGE_CONDITION_TYPES:
        return
    if kind.startswith("minecraft:"):
        report.error(
            where,
            f"type de condition que le moteur ne connaît pas : {kind} — il vaut faux, "
            "le pool est sauté en silence",
        )
    else:
        report.warn(where, f"type de condition propre à un mod ({kind}) : sans écouteur il vaut faux")


def check_functions(where: str, functions: object, report: Report) -> None:
    if not isinstance(functions, list):
        report.error(where, "`functions` doit être une liste")
        return
    for index, function in enumerate(functions):
        here = f"{where}[{index}]"
        if not isinstance(function, dict):
            report.error(here, "fonction attendue (objet)")
            continue
        if "function" in function and "type" not in function:
            report.error(
                here,
                "la fonction porte la clé `function` : le moteur lit `type` — la fonction "
                "serait ignorée en silence ; écrire {\"type\": ...}",
            )
            continue
        kind = function.get("type")
        if not isinstance(kind, str):
            report.error(here, "fonction sans `type`")
            continue
        if kind not in FUNCTION_TYPES:
            report.warn(
                here,
                f"fonction que le moteur ne traite pas encore : {kind} — elle est traversée "
                "sans effet, l'objet ne portera donc pas ce qu'elle demande",
            )


def check_entry(where: str, entry: object, report: Report) -> None:
    if not isinstance(entry, dict):
        report.error(where, "entrée de pool attendue (objet)")
        return
    kind = entry.get("type")
    if not isinstance(kind, str):
        report.error(where, "entrée sans `type` : elle ne produira jamais rien")
    elif kind in UNREAD_ENTRY_TYPES:
        report.error(
            where,
            f"{kind} n'est pas développé par l'évaluateur de butin de bloc : "
            "l'entrée ne lâche rien",
        )
    elif kind not in ITEM_ENTRY_TYPES:
        report.error(where, f"type d'entrée que le moteur ne connaît pas : {kind}")
    elif kind in COMPOSITE_ENTRY_TYPES:
        children = entry.get("children")
        if not isinstance(children, list) or not children:
            report.error(where, f"{kind} sans `children` (liste non vide) : aucune branche")
        else:
            for index, child in enumerate(children):
                check_entry(f"{where}.children[{index}]", child, report)
    elif kind == "minecraft:item":
        if "name" not in entry:
            report.error(where, "entrée `minecraft:item` sans `name` : elle lâcherait de l'air")
    elif kind == "minecraft:loot_table":
        value = entry.get("value")
        if isinstance(value, str):
            check_id(where, value, report)
        elif "name" in entry:
            report.error(
                where,
                "table imbriquée nommée par `name` (forme 1.20) : le moteur ne résout que "
                "`value`, donc l'entrée ne lâche rien ; écrire {\"value\": \"<id>\"}",
            )
        elif not isinstance(value, dict):
            report.error(where, "entrée `minecraft:loot_table` sans `value` (id ou table inline)")
    if "condition" in entry:
        check_condition(f"{where}.condition", entry["condition"], report)
    if "conditions" in entry:
        conds = entry["conditions"]
        if not isinstance(conds, list):
            report.error(where, "`conditions` doit être une liste")
        else:
            for index, cond in enumerate(conds):
                check_condition(f"{where}.conditions[{index}]", cond, report)
    if "functions" in entry:
        check_functions(f"{where}.functions", entry["functions"], report)


def check_loot_table(
    root: Path,
    path: Path,
    table: object,
    report: Report,
    owned: set[str],
    blocks: set[str],
    items: set[str],
    vanilla: set[str] | None,
) -> None:
    where = str(path.relative_to(root))
    if not isinstance(table, dict):
        report.error(where, "une table de butin doit être un objet JSON")
        return

    pools = table.get("pools")
    if pools is None:
        if table.get("type") == "minecraft:empty":
            # Vanilla écrit une table vide ainsi : pas de pool, pas de butin.
            report.warn(where, "table `minecraft:empty` sans `pools` (idiome vanilla, rien à lâcher)")
            return
        report.error(where, "`pools` absent : une table sans pool est invalide")
        return
    if not isinstance(pools, list):
        report.error(where, "`pools` doit être une liste")
        return
    if not pools:
        report.error(where, "`pools` vide : la table ne lâche jamais rien")

    declared_type = table.get("type")
    is_block_table = "/loot_table/blocks/" in "/" + where
    if declared_type is None:
        report.warn(
            where,
            "`type` absent à la racine : vanilla l'exige, le moteur l'ignore — table roulée "
            "par du code du mod, pas par le butin de bloc",
        )
    elif is_block_table and declared_type != "minecraft:block":
        report.warn(where, f"`type` = {declared_type!r} pour une table placée sous blocks/")

    for index, pool in enumerate(pools):
        here = f"{where}: pools[{index}]"
        if not isinstance(pool, dict):
            report.error(here, "pool attendu (objet)")
            continue
        entries = pool.get("entries")
        if not isinstance(entries, list) or not entries:
            report.error(here, "`entries` absent ou vide : le pool ne produit rien")
        else:
            for position, entry in enumerate(entries):
                check_entry(f"{here}.entries[{position}]", entry, report)
        rolls = pool.get("rolls")
        if rolls is None:
            report.error(
                here,
                "`rolls` absent : le moteur compte 0 tour et le pool ne lâche rien",
            )
        elif not isinstance(rolls, (int, float, dict)):
            report.error(here, "`rolls` doit être un nombre ou un tirage uniforme")
        if "condition" in pool and "conditions" in pool:
            report.warn(here, "`condition` et `conditions` à la fois : les deux sont exigées")
        if "condition" in pool:
            check_condition(f"{here}.condition", pool["condition"], report)
        if "conditions" in pool:
            conds = pool["conditions"]
            if not isinstance(conds, list):
                report.error(here, "`conditions` doit être une liste")
            else:
                for position, cond in enumerate(conds):
                    check_condition(f"{here}.conditions[{position}]", cond, report)
        if "functions" in pool:
            check_functions(f"{here}.functions", pool["functions"], report)

    sequence = table.get("random_sequence")
    if sequence is not None:
        ident = check_id(where, sequence, report)
        # Le datagen écrit `<ns>:<chemin de la table>`, par exemple
        # `minecolonies:blocks/blockhutbuilder`.
        parts = path.relative_to(root).as_posix().split("/")
        expected = f"{parts[1]}:{'/'.join(parts[3:])}".removesuffix(".json")
        if ident and ident != expected:
            report.warn(where, f"`random_sequence` = {ident!r} (le datagen écrit {expected!r})")

    check_entry_ids(where, table, report, owned, blocks, items, vanilla)


def walk_strings(value: object):
    if isinstance(value, str):
        yield value
    elif isinstance(value, list):
        for item in value:
            yield from walk_strings(item)
    elif isinstance(value, dict):
        for item in value.values():
            yield from walk_strings(item)


def check_entry_ids(
    where: str,
    table: object,
    report: Report,
    owned: set[str],
    blocks: set[str],
    items: set[str],
    vanilla: set[str] | None,
) -> None:
    """Croise les ids nommés par la table avec ce que le port déclare."""
    if not isinstance(table, dict):
        return
    for pool in table.get("pools", []) if isinstance(table.get("pools"), list) else []:
        if not isinstance(pool, dict):
            continue
        for entry in pool.get("entries", []) if isinstance(pool.get("entries"), list) else []:
            if not isinstance(entry, dict):
                continue
            name = entry.get("name")
            if not isinstance(name, str):
                continue
            ident = check_id(where, name, report)
            if ident is None:
                continue
            namespace, object_path = ident.split(":", 1)
            if namespace in owned:
                if object_path not in blocks and object_path not in items:
                    report.error(
                        where,
                        f"l'objet {ident} n'est pas déclaré par le port "
                        f"(data/{namespace}/horizon/{{block,item}}/{object_path}.json) : "
                        "le bloc lâcherait un objet inexistant",
                    )
            elif vanilla is not None and ident not in vanilla:
                report.error(where, f"l'objet vanilla {ident} n'existe pas")


# --- tags ---------------------------------------------------------------------------


def split_tag_path(relative: str) -> tuple[str, str, str] | None:
    """`data/<ns>/tags/<registre>/<chemin>.json` -> (ns, registre, chemin du tag).

    Le registre est le plus long préfixe connu (`block`, `worldgen/biome`) ; tout ce
    qui suit appartient au chemin du tag (`mineable/axe`, `has_structure/ship`).
    """
    parts = relative.split("/")
    if len(parts) < 5 or parts[0] != "data" or parts[2] != "tags":
        return None
    tail = parts[3:-1]
    registry = ""
    for size in (2, 1):
        candidate = "/".join(tail[:size])
        if candidate in TAG_FOLDERS:
            registry = candidate
            break
    else:
        registry = tail[0] if tail else ""
    tag_path = "/".join(tail[len(registry.split("/")) if registry else 0:] + [parts[-1].removesuffix(".json")])
    return parts[1], registry, tag_path


def check_tag(
    root: Path,
    path: Path,
    tag: object,
    report: Report,
    owned: set[str],
    blocks: set[str],
    items: set[str],
    tag_index: set[tuple[str, str, str]],
) -> None:
    where = path.relative_to(root).as_posix()
    split = split_tag_path(where)
    if split is None:
        report.error(where, "chemin de tag inattendu (attendu data/<ns>/tags/<registre>/…)")
        return
    namespace, registry, _ = split
    top = where.split("/")[3]
    if top in PLURAL_FOLDERS:
        report.error(
            where,
            f"dossier de registre `{top}` : 26.3 lit la forme au singulier et ignore "
            "le pluriel en silence",
        )
    elif not registry:
        report.warn(where, f"dossier de registre inconnu : {top!r}")
    if namespace not in owned and namespace not in SHARED_NAMESPACES:
        report.error(
            where,
            f"un mod ne peut pas écrire dans le namespace {namespace!r} "
            "(seulement le sien, `minecraft` et `c`, et sous `tags/` pour ces deux derniers)",
        )

    if not isinstance(tag, dict):
        report.error(where, "un tag doit être un objet JSON")
        return
    values = tag.get("values")
    if values is None:
        report.error(where, "`values` absent : la clé obligatoire d'un tag")
        return
    if not isinstance(values, list):
        report.error(where, "`values` doit être une liste")
        return
    if not values:
        report.warn(where, "`values` vide : le tag ne contient rien")

    seen: dict[str, int] = {}
    unresolved_tags: list[str] = []
    inert: list[str] = []
    for index, value in enumerate(values):
        here = f"{where}: values[{index}]"
        if isinstance(value, dict):
            if "id" not in value:
                report.error(here, "objet d'entrée de tag sans `id`")
                continue
            ident = check_id(here, value["id"], report, allow_tag=True)
        else:
            ident = check_id(here, value, report, allow_tag=True)
        if ident is None:
            continue
        seen[ident] = seen.get(ident, 0) + 1

        namespace_of_entry = ident.removeprefix("#").split(":", 1)[0]
        if namespace_of_entry == "forge":
            report.warn(
                here,
                f"{ident} : le namespace `forge` n'existe plus en 26.3 (les tags de "
                "convention vivent sous `c`)",
            )
        if ident.startswith("#"):
            target_namespace, target_path = ident[1:].split(":", 1)
            if target_namespace in owned and (target_namespace, registry, target_path) not in tag_index:
                unresolved_tags.append(
                    f"{ident} (aucun data/{target_namespace}/tags/{registry}/{target_path}.json)"
                )
        elif namespace_of_entry in owned:
            name = ident.split(":", 1)[1]
            known = blocks if registry == "block" else items if registry == "item" else None
            if known is not None and name not in known:
                inert.append(ident)

    for missing in unresolved_tags:
        report.error(
            where,
            f"renvoi de tag qui ne résout rien dans le port : {missing}",
        )
    if inert:
        preview = ", ".join(inert[:5]) + (" ..." if len(inert) > 5 else "")
        report.warn(
            where,
            f"{len(inert)} membre{'s' if len(inert) > 1 else ''} "
            f"{'nomment' if len(inert) > 1 else 'nomme'} un objet que le port ne déclare pas — "
            f"inerte{'s' if len(inert) > 1 else ''} tant qu'il manque : {preview}",
        )

    duplicates = sorted(ident for ident, count in seen.items() if count > 1)
    if duplicates:
        report.warn(
            where,
            f"{len(duplicates)} entrée(s) en double (le chargeur dédoublonne, le fichier ment) : "
            + ", ".join(duplicates[:6])
            + (" ..." if len(duplicates) > 6 else ""),
        )
    if "replace" in tag and not isinstance(tag["replace"], bool):
        report.error(where, "`replace` doit être un booléen")


# --- couverture ---------------------------------------------------------------------


def check_coverage(report: Report, blocks: set[str], tables: set[str], broken: set[str]) -> None:
    """Chaque bloc du port doit avoir sa table : sinon il ne lâche rien."""
    for name in sorted(blocks - tables):
        report.error(
            f"data/<ns>/loot_table/blocks/{name}.json",
            "table absente pour un bloc déclaré : casser ce bloc ne lâcherait rien",
        )
    for name in sorted(tables - blocks - broken):
        report.warn(
            f"data/<ns>/loot_table/blocks/{name}.json",
            "table d'un bloc que le port ne déclare pas : donnée morte tant que le bloc manque",
        )


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="Vérifie les tables de butin et les tags du port.")
    parser.add_argument("--root", default=".", help="racine du port (défaut : répertoire courant)")
    parser.add_argument("--strict", action="store_true", help="traite les avertissements comme des erreurs")
    parser.add_argument("--quiet", action="store_true", help="n'imprime que les problèmes")
    parser.add_argument(
        "--vanilla",
        metavar="FICHIER",
        help="JSON contenant la liste des ids vanilla (blocs et items) pour croiser les ids `minecraft:`",
    )
    args = parser.parse_args(argv)

    root = Path(args.root).resolve()
    report = Report()
    data = root / "data"
    if not data.is_dir():
        report.error(str(data), "aucun dossier `data/` : ce n'est pas la racine d'un mod de contenu")

    vanilla: set[str] | None = None
    if args.vanilla:
        loaded = load_json(Path(args.vanilla), report)
        if isinstance(loaded, list):
            vanilla = {str(entry) for entry in loaded}
        else:
            report.error(args.vanilla, "liste JSON d'identifiants attendue")

    owned = manifest_namespaces(root, report)
    blocks = declared(root, "block")
    items = declared(root, "item")

    tables: set[str] = set()
    broken: set[str] = set()
    tag_files = 0
    loot_files = 0

    if data.is_dir():
        files = sorted(data.rglob("*.json"))
        for path in files:
            if not check_path_parts(path, root, report):
                continue
            relative = path.relative_to(root).as_posix()
            if "/loot_table/" in relative:
                loot_files += 1
                # Seules les tables placées sous `loot_table/blocks/` sont des tables de
                # bloc ; les autres (coffres, entités, pêche, recettes) ne couvrent aucun bloc.
                if relative.split("/loot_table/", 1)[1].startswith("blocks/"):
                    tables.add(path.stem)
                before = len(report.errors)
                payload = load_json(path, report, relative)
                if payload is not None:
                    check_loot_table(root, path, payload, report, owned, blocks, items, vanilla)
                if len(report.errors) > before:
                    broken.add(path.stem)
            elif "/tags/" in relative:
                tag_files += 1

        # Les `#renvois` d'un tag vers un autre tag de nos namespaces doivent résoudre,
        # donc on indexe tous les tags avant d'en vérifier un seul.
        tag_index: set[tuple[str, str, str]] = set()
        for path in files:
            split = split_tag_path(path.relative_to(root).as_posix())
            if split is not None:
                tag_index.add(split)

        for path in files:
            relative = path.relative_to(root).as_posix()
            if "/tags/" not in relative:
                continue
            payload = load_json(path, report, relative)
            if payload is not None:
                check_tag(root, path, payload, report, owned, blocks, items, tag_index)

        check_coverage(report, blocks, tables, broken)

    for warning in report.warnings:
        print(f"avertissement : {warning}")
    for error in report.errors:
        print(f"ERREUR : {error}")

    if not args.quiet:
        print()
        print(f"loot tables relues : {loot_files} ({len(tables)} bloc(s) couvert(s))")
        print(f"tags relus         : {tag_files}")
        print(f"blocs déclarés     : {len(blocks)}")
        print(f"problèmes          : {len(report.errors)} erreur(s), {len(report.warnings)} avertissement(s)")

    if report.errors or (args.strict and report.warnings):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
