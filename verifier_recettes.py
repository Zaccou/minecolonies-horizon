#!/usr/bin/env python3
"""Relit toutes les recettes portées et vérifie qu'elles sont chargeables par Horizon 26.3.

    python3 verifier_recettes.py            # résumé + une ligne par problème
    python3 verifier_recettes.py --liste    # une ligne par recette, avec type et résultat

S'appelle `verifier_recettes.py` et non `verifier.py` parce qu'un autre agent du même dossier
(tranche butin/tags) tient déjà un `verifier.py` pour ses fichiers ; celui-ci ne vérifie que les
recettes et ne l'écrase pas. Les deux sont indépendants.

Ce qu'il vérifie, et pourquoi :

1. **JSON valide** — un fichier illisible fait sauter la recette (rien ne passe sans `serde_json`).
2. **`type` présent et connu** — un serialiseur que personne n'enregistre n'est pas ignoré :
   `Recipes::from_resolved` refuse **toute** la table (`crates/horizon-client/src/crafting.rs:1622-1632`
   et `crafting/mod_kinds.rs:24-43`). C'est pour ça que `minecolonies:composting` et
   `minecolonies:zero_waste` sont dans `recettes-custom/`, et ce script échoue s'il en trouve
   dans `recipe/`.
3. **`result` présent et bien formé** — objet à `id` (`loot.rs:459-470` : la clé `item` des versions
   antérieures n'est pas lue) ou chaîne nue, `count` entier dans 1..=99 (`crafting.rs:83-94`).
4. **Ingrédients présents et en forme 26.3** — `"id"`, `"#tag"` ou `["id", …]`, jamais l'objet
   `{"item": …}` / `{"tag": …}` de 1.21.1 (`horizon-port-pack/src/carry.rs:282-313`,
   `crates/horizon-mod-vocab/src/__private/ingredient_parser.rs:143-152`).
5. **Aucun id que la vanille a renommé** — `minecraft:chain` est `minecraft:iron_chain` depuis 26.3
   (`carry.rs:351-355`), et un fichier qui nomme l'ancien ne résout rien.
6. **Cohérence de la forme** — `key` et `pattern` pour une façonnée, `ingredients` pour une sans
   forme, `ingredient` + `cookingtime` + `experience` pour une cuisson, et chaque caractère du
   `pattern` présent dans `key`.

Les items absents du port ne sont **pas** une erreur ici : Horizon garde la recette, elle ne
produit simplement rien de plaçable. Cette liste est dans `MANQUANTS.md`, écrit par
`convertir_recettes.py`.
"""

import json
import sys
from collections import Counter
from pathlib import Path

RACINE = Path(__file__).resolve().parent
RECETTES = RACINE / "data/minecolonies/recipe"
PARQUEES = RACINE / "recettes-custom"

# La table des ids que la vanille a renommés, tenue à un seul endroit : celle du convertisseur, qui
# les a déjà réécrits. Sans elle, ce script ne saurait pas dire qu'un `minecraft:chain` oublié ne
# résout aucun item en 26.3.
sys.path.insert(0, str(RACINE))
try:
    from convertir_recettes import IDS_RENOMMES
except ImportError:  # le vérificateur reste utilisable seul, il en vérifie alors un peu moins
    IDS_RENOMMES = {}

FAÇONNEE = "minecraft:crafting_shaped"
SANS_FORME = "minecraft:crafting_shapeless"
CUISSONS = {
    "minecraft:smelting",
    "minecraft:smoking",
    "minecraft:blasting",
    "minecraft:campfire_cooking",
}
TYPES_CONNUS = {FAÇONNEE, SANS_FORME} | CUISSONS


class Problèmes:
    """Les erreurs trouvées, fichier par fichier ; le script sort en 1 s'il y en a une."""

    def __init__(self) -> None:
        self.par_fichier: dict[str, list[str]] = {}

    def ajouter(self, fichier: str, message: str) -> None:
        self.par_fichier.setdefault(fichier, []).append(message)

    def __len__(self) -> int:
        return sum(len(v) for v in self.par_fichier.values())


def est_un_id(valeur) -> bool:
    """Un identifiant `namespace:path` — un seul deux-points, rien de vide."""
    if not isinstance(valeur, str):
        return False
    namespace, _, chemin = valeur.partition(":")
    return bool(namespace) and bool(chemin) and ":" not in chemin and " " not in valeur


def verifier_id(valeur: str, où: str, problèmes: Problèmes, fichier: str) -> None:
    """Un id d'item : bien formé, et pas un id que la vanille a renommé."""
    if not est_un_id(valeur):
        problèmes.ajouter(fichier, f"{où} : identifiant d'item mal formé `{valeur}`")
        return
    if valeur in IDS_RENOMMES:
        problèmes.ajouter(
            fichier,
            f"{où} : `{valeur}` a été renommé `{IDS_RENOMMES[valeur]}` en 26.3 ; l'ancien id ne "
            "résout aucun item",
        )


def verifier_ingredient(valeur, où: str, problèmes: Problèmes, fichier: str) -> None:
    """Un ingrédient en forme 26.3 : chaîne, `#tag`, ou liste de ces chaînes."""
    if isinstance(valeur, list):
        if not valeur:
            problèmes.ajouter(fichier, f"{où} : liste d'ingrédients vide")
            return
        for i, entrée in enumerate(valeur):
            verifier_ingredient(entrée, f"{où}[{i}]", problèmes, fichier)
        return
    if not isinstance(valeur, str):
        problèmes.ajouter(
            fichier,
            f"{où} : un ingrédient s'écrit \"id\", \"#tag\" ou [\"id\", …], pas "
            f"{json.dumps(valeur, ensure_ascii=False)} (forme 1.21.1, illisible en 26.3)",
        )
        return
    if valeur.startswith("#"):
        if not est_un_id(valeur[1:]):
            problèmes.ajouter(fichier, f"{où} : tag mal formé `{valeur}`")
    else:
        verifier_id(valeur, où, problèmes, fichier)


def verifier_resultat(valeur, problèmes: Problèmes, fichier: str) -> None:
    """Le `result` : chaîne nue, ou objet à `id` (+ `count` borné)."""
    if isinstance(valeur, str):
        verifier_id(valeur, "result", problèmes, fichier)
        return
    if not isinstance(valeur, dict):
        problèmes.ajouter(fichier, f"result : ni chaîne ni objet ({type(valeur).__name__})")
        return
    if "item" in valeur:
        problèmes.ajouter(
            fichier,
            "result : la clé `item` n'est plus lue en 26.3, il faut `id` "
            f"({json.dumps(valeur, ensure_ascii=False)})",
        )
    if "id" not in valeur:
        problèmes.ajouter(fichier, "result : pas de clé `id`")
        return
    verifier_id(valeur["id"], "result", problèmes, fichier)
    if "count" in valeur:
        compte = valeur["count"]
        if not isinstance(compte, int) or isinstance(compte, bool) or not 1 <= compte <= 99:
            problèmes.ajouter(
                fichier, f"result : `count` hors de 1..99 (`{compte}`), la recette est ignorée"
            )


def verifier_fichier(chemin: Path, problèmes: Problèmes) -> str | None:
    """Vérifie une recette ; renvoie son type quand il a pu être lu."""
    nom = chemin.name
    try:
        recette = json.loads(chemin.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as erreur:
        problèmes.ajouter(nom, f"JSON illisible : {erreur}")
        return None
    if not isinstance(recette, dict):
        problèmes.ajouter(nom, f"la racine n'est pas un objet ({type(recette).__name__})")
        return None

    typ = recette.get("type")
    if not isinstance(typ, str):
        problèmes.ajouter(nom, "pas de `type`")
        return None
    if typ not in TYPES_CONNUS:
        problèmes.ajouter(
            nom,
            f"`type` {typ} : serialiseur que le moteur n'enregistre pas — il ferait échouer "
            "TOUTE la table de recettes (crafting.rs:1622-1632)",
        )
        return typ
    if "result" not in recette:
        problèmes.ajouter(nom, f"{typ} : pas de `result`")

    if typ == FAÇONNEE:
        motif = recette.get("pattern")
        cles = recette.get("key")
        if not isinstance(motif, list) or not motif or not all(isinstance(r, str) for r in motif):
            problèmes.ajouter(nom, "pattern : absent, vide, ou pas une liste de chaînes")
            motif = []
        if not isinstance(cles, dict) or not cles:
            problèmes.ajouter(nom, "key : absent ou vide")
            cles = {}
        largeurs = {len(r) for r in motif}
        if len(largeurs) > 1:
            problèmes.ajouter(nom, f"pattern : lignes de largeurs différentes {sorted(largeurs)}")
        for i, ligne in enumerate(motif):
            for caractère in ligne:
                if caractère != " " and caractère not in cles:
                    problèmes.ajouter(
                        nom, f"pattern ligne {i} : `{caractère}` n'a pas d'entrée dans `key`"
                    )
        for clé, ingrédient in cles.items():
            if len(clé) != 1:
                problèmes.ajouter(nom, f"key : `{clé}` n'est pas un caractère unique")
            verifier_ingredient(ingrédient, f"key.{clé}", problèmes, nom)
    elif typ == SANS_FORME:
        ingrédients = recette.get("ingredients")
        if not isinstance(ingrédients, list) or not ingrédients:
            problèmes.ajouter(nom, "ingredients : absent ou vide")
        else:
            for i, ingrédient in enumerate(ingrédients):
                verifier_ingredient(ingrédient, f"ingredients[{i}]", problèmes, nom)
    else:
        if "ingredient" not in recette:
            problèmes.ajouter(nom, f"{typ} : pas d'`ingredient`")
        else:
            verifier_ingredient(recette["ingredient"], "ingredient", problèmes, nom)
        if not isinstance(recette.get("cookingtime"), int):
            problèmes.ajouter(
                nom,
                "cookingtime : absent — la vanille exige ce champ, le moteur retombe à 200 ticks",
            )
        expérience = recette.get("experience")
        if not isinstance(expérience, (int, float)) or isinstance(expérience, bool):
            problèmes.ajouter(
                nom, "experience : absent — la vanille exige ce champ, le moteur retombe à 0"
            )

    if "result" in recette:
        verifier_resultat(recette["result"], problèmes, nom)
    return typ


def main() -> int:
    liste = "--liste" in sys.argv[1:]

    if not RECETTES.is_dir():
        print(f"{RECETTES} absent : lancer convertir_recettes.py d'abord", file=sys.stderr)
        return 2
    fichiers = sorted(RECETTES.glob("*.json"))
    if not fichiers:
        print(f"aucune recette dans {RECETTES}", file=sys.stderr)
        return 2

    problèmes = Problèmes()
    par_type = Counter()
    for chemin in fichiers:
        typ = verifier_fichier(chemin, problèmes)
        if typ:
            par_type[typ] += 1
        if liste:
            nom = "?"
            try:
                resultat = json.loads(chemin.read_text(encoding="utf-8")).get("result")
                nom = resultat if isinstance(resultat, str) else (resultat or {}).get("id", "?")
            except (OSError, json.JSONDecodeError):
                pass
            print(f"{chemin.name:45s} {typ or '?':32s} -> {nom}")

    # Une recette d'un type connu restée dans recettes-custom/ ne serait jamais chargée : c'est le
    # genre d'oubli qu'une relecture rate et qu'un script attrape.
    for recherche in ("*.json", "*/*.json"):
        for chemin in PARQUEES.glob(recherche):
            if verifier_fichier(chemin, Problèmes()) in TYPES_CONNUS:
                problèmes.ajouter(
                    chemin.name,
                    f"recette d'un type connu restée dans {PARQUEES.name}/ : elle ne sera "
                    "jamais chargée",
                )

    for nom, messages in sorted(problèmes.par_fichier.items()):
        for message in messages:
            print(f"{nom}: {message}")

    print()
    print(f"{len(fichiers)} recettes lues, {len(problèmes)} problème(s)")
    for typ, n in sorted(par_type.items(), key=lambda kv: (-kv[1], kv[0])):
        print(f"  {n:4d}  {typ}")
    return 1 if len(problèmes) else 0


if __name__ == "__main__":
    sys.exit(main())
