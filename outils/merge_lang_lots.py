#!/usr/bin/env python3
"""Fusionne les lots `LANG_*.json` dans `assets/minecolonies/lang/en_us.json`.

Regles, verifiees et non contournables par ce script :
  - ajouts seuls : une cle deja presente n'est jamais reecrite, sauf si sa valeur est
    identique au lot (compte comme « identique », pas comme ajout) ;
  - une cle presente avec une valeur DIFFERENTE est un conflit : le script s'arrete
    sans rien ecrire, et rend la liste des conflits ;
  - le fichier de sortie est trie par cle, sans BOM, avec un newline final, et
    re-serialise exactement comme l'existant (`indent=2`, UTF-8, pas d'echappement).

Usage :
  python3 outils/merge_lang_lots.py            # simulation, n'ecrit rien
  python3 outils/merge_lang_lots.py --write    # ecrit en_us.json
  python3 outils/merge_lang_lots.py --only LANG_plats.json LANG_content_blocs8.json
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANG = ROOT / "assets/minecolonies/lang/en_us.json"


def load(path: Path) -> dict[str, str]:
    """Un lot porte ses cles sous `en_us` ; `en_us.json` les porte a la racine."""
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        raise SystemExit(f"{path.name}: la racine n'est pas un objet")
    if "en_us" in data:
        sub = data["en_us"]
        if not isinstance(sub, dict):
            raise SystemExit(f"{path.name}: `en_us` n'est pas un objet")
        return sub
    return data


def main() -> int:
    args = [a for a in sys.argv[1:] if a != "--write"]
    write = "--write" in sys.argv[1:]
    files = sorted(p for p in ROOT.glob("LANG_*.json"))
    if args:
        files = [ROOT / a for a in args]
    before = load(LANG)

    added: dict[str, tuple[str, str]] = {}
    same = 0
    conflicts: list[tuple[str, str, str, str]] = []
    for path in files:
        for key, value in load(path).items():
            if key in before:
                if before[key] == value:
                    same += 1
                else:
                    conflicts.append((key, before[key], value, path.name))
                continue
            if key in added and added[key][1] != value:
                conflicts.append((key, added[key][1], value, path.name))
                continue
            added[key] = (path.name, value)

    print(f"# lots lus                : {len(files)}")
    print(f"# cles dans en_us.json    : {len(before)} avant")
    print(f"# cles ajoutees           : {len(added)}")
    print(f"# deja presentes, identiques: {same}")
    print(f"# conflits                : {len(conflicts)}")
    for key, old, new, src in conflicts:
        print(f"CONFLIT {key}: en_us={old!r} vs {src}={new!r} -> rien n'est ecrit")
    if conflicts:
        return 1
    if not added:
        print("rien a faire")
        return 0

    print()
    print("## cles ajoutees (cle, lot, valeur)")
    for key in sorted(added):
        src, value = added[key]
        print(f"+ {key} = {value!r}  [{src}]")

    merged = dict(before)
    merged.update({k: v for k, (_, v) in added.items()})
    text = json.dumps(merged, indent=2, ensure_ascii=False, sort_keys=True) + "\n"
    # Relecture : la sortie doit relire exactement l'union attendue, triee.
    assert json.loads(text) == merged
    assert list(json.loads(text)) == sorted(merged)
    if write:
        LANG.write_text(text, encoding="utf-8")
        print()
        print(f"ecrit: {LANG.relative_to(ROOT)} ({len(merged)} cles)")
    else:
        print()
        print("simulation seulement (--write pour ecrire)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
