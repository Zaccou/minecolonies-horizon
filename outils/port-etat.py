#!/usr/bin/env python3
"""port-etat.py — l'etat du port MineColonies -> Horizon, mesure sur une reference git.

Pourquoi une reference et non le dossier de travail : l'ancien script
(~/bin/port-etat.py) mesurait `REPO = .../port-minecolonies`, reste sur `master`,
et publiait donc `commit : 3c84be50` (master) alors que les tickets fusionnes
vivent sur `bureau/integration` — la page /port sous-estimait le port.

Ici on extrait l'arbre d'une reference par
    git archive <ref> src | tar -x -C <tmp>
puis on compte sur l'extraction, jamais sur l'etat du dossier de travail
(un fichier non commis ne change aucun compteur, un fichier commis sur une
autre branche non plus).

Compteurs (les memes definitions que les commandes git de controle) :
  - fichiers `.rs` sous `src/` :
        git ls-tree -r --name-only <ref> -- src | grep -c "\\.rs$"
  - `pub mod` dans `src/lib.rs` :
        git show <ref>:src/lib.rs | grep -c "^pub mod"
  - `#[test]` dans `src/*.rs` :
        git grep -h "#\\[test\\]" <ref> -- "src/*.rs" | wc -l
  - paquets Java couverts : methode de ~/bin/couverture_paquets.py — pour
    chaque dossier de `--java` contenant des `.java`, une classe est « citee »
    si son nom apparait comme identifiant dans le Rust mesure ; le paquet est
    « absent » si aucune classe n'est citee, « couvert » si au moins la moitie
    le sont, « partiel » sinon. Presence d'un nom, pas fidelite : un paquet
    porte sous un autre nom de module sort donc « absent » a tort.

Usage :
    port-etat.py [--ref <reference git>] [--java <racine java>]
                 [--out <fichier.md>] [--repo <depot git>]

Defauts : `--ref bureau/integration`, `--java` = les sources MineColonies de
la machine, `--repo` = le depot contenant ce script (parent de `outils/`).
Sans `--out`, le texte est imprime ; avec `--out`, il est aussi ecrit dans le
fichier (c'est ainsi que le service le publie dans ETAT.md).
"""
import argparse
import os
import re
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

JAVA_DEFAUT = Path(
    "/home/zaccou/opencode-server/workspace/minecolonies-src/"
    "src/main/java/com/minecolonies"
)
# Meme racine Java vue depuis le conteneur (les autres scripts d'outils/ y
# pointent aussi) : repli seulement si le chemin hote n'existe pas.
JAVA_CONTENEUR = Path(
    "/workspace/minecolonies-src/src/main/java/com/minecolonies"
)
IDENTIFIANT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


def java_defaut() -> Path:
    return JAVA_DEFAUT if JAVA_DEFAUT.is_dir() else JAVA_CONTENEUR


def _git_ok(repo: Path) -> bool:
    return (
        subprocess.run(
            ["git", "-C", str(repo), "rev-parse", "--git-dir"],
            capture_output=True,
            text=True,
        ).returncode
        == 0
    )


def depot_defaut() -> Path:
    """Le depot du script, sauf si son .git est illisible d'ici.

    Cas du worktree vu depuis le conteneur : le gitfile pointe le chemin hote
    (/home/zaccou/...), absent du conteneur, alors que le depot principal —
    meme magasin d'objets que le worktree — est monte en /workspace/.
    """
    infere = Path(__file__).resolve().parent.parent
    if _git_ok(infere):
        return infere
    for candidat in (
        Path("/workspace/port-minecolonies"),
        Path("/home/zaccou/opencode-server/workspace/port-minecolonies"),
    ):
        if _git_ok(candidat):
            return candidat
    return infere


def git(repo: Path, *args: str) -> str:
    p = subprocess.run(
        ["git", "-C", str(repo), *args], capture_output=True, text=True
    )
    if p.returncode != 0:
        raise SystemExit(
            f"git {' '.join(args)} a echoue dans {repo} :\n{p.stderr.strip()}"
        )
    return p.stdout.strip()


def extraire(repo: Path, ref: str, tmp: Path) -> Path:
    """git archive <ref> src | tar -x -C <tmp>, puis rend le `src/` extrait."""
    archive = subprocess.Popen(
        ["git", "-C", str(repo), "archive", ref, "src"],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    tar = subprocess.Popen(
        ["tar", "-x", "-C", str(tmp)],
        stdin=archive.stdout,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    archive.stdout.close()
    _, err_tar = tar.communicate()
    _, err_git = archive.communicate()
    if archive.returncode != 0:
        raise SystemExit(
            f"git archive {ref} a echoue :\n{err_git.decode('utf-8', 'ignore').strip()}"
        )
    if tar.returncode != 0:
        raise SystemExit(
            f"tar de l'archive de {ref} a echoue :\n{err_tar.decode('utf-8', 'ignore').strip()}"
        )
    src = tmp / "src"
    if not src.is_dir():
        raise SystemExit(f"l'archive de {ref} ne contient pas de dossier src/")
    return src


def compter_rust(src: Path):
    """(fichiers .rs, `pub mod` de lib.rs, occurrences de #[test], identifiants)."""
    fichiers = sorted(src.rglob("*.rs"))
    tests = 0
    identifiants = set()
    for f in fichiers:
        try:
            texte = f.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        tests += texte.count("#[test]")
        identifiants.update(IDENTIFIANT.findall(texte))
    lib = src / "lib.rs"
    if not lib.exists():
        raise SystemExit(f"pas de src/lib.rs dans l'arbre mesure ({lib})")
    pub_mod = sum(
        1
        for ligne in lib.read_text(encoding="utf-8", errors="ignore").splitlines()
        if ligne.startswith("pub mod")
    )
    return len(fichiers), pub_mod, tests, identifiants


def couverture_java(java: Path, identifiants: set):
    """Paquets Java : absent (0 citee), couvert (>= 1/2 citees), partiel sinon."""
    if not java.is_dir():
        raise SystemExit(f"racine Java introuvable : {java}")
    paquets = []
    for dossier, _sous, fichiers in os.walk(java):
        classes = [f[:-5] for f in fichiers if f.endswith(".java")]
        if not classes:
            continue
        lignes = 0
        for f in fichiers:
            if f.endswith(".java"):
                try:
                    with open(
                        os.path.join(dossier, f), encoding="utf-8", errors="ignore"
                    ) as fh:
                        lignes += sum(1 for _ in fh)
                except OSError:
                    pass
        citees = sum(1 for c in classes if c in identifiants)
        paquets.append(
            {
                "pkg": os.path.relpath(dossier, java),
                "classes": len(classes),
                "lines": lignes,
                "hit": citees,
                "absent": citees == 0,
                "couvert": citees / len(classes) >= 0.5,
            }
        )
    return paquets


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument(
        "--ref",
        default="bureau/integration",
        help="reference git mesuree (defaut : bureau/integration)",
    )
    ap.add_argument(
        "--java",
        default=None,
        help="racine des sources Java MineColonies (defaut : chemin de la machine)",
    )
    ap.add_argument(
        "--out",
        default=None,
        help="fichier markdown a ecrire (ex. ETAT.md) ; sans lui, impression seule",
    )
    ap.add_argument(
        "--repo",
        default=None,
        help="depot git contenant les references "
        "(defaut : le depot de ce script, parent de outils/)",
    )
    args = ap.parse_args()

    repo = Path(args.repo) if args.repo else depot_defaut()
    java = Path(args.java) if args.java else java_defaut()
    commit = git(repo, "rev-parse", "--short", args.ref)

    with tempfile.TemporaryDirectory(prefix="port-etat-") as tmp_brut:
        src = extraire(repo, args.ref, Path(tmp_brut))
        fichiers, pub_mod, tests, identifiants = compter_rust(src)

    paquets = couverture_java(java, identifiants)
    absents = sorted((p for p in paquets if p["absent"]), key=lambda p: -p["lines"])
    partiels = sorted(
        (p for p in paquets if not p["absent"] and not p["couvert"]),
        key=lambda p: -p["lines"],
    )
    couverts = len(paquets) - len(absents) - len(partiels)

    out = []
    out.append("# Etat du port MineColonies -> Horizon")
    out.append("")
    out.append(
        f"**Genere le {datetime.now(timezone.utc):%Y-%m-%d %H:%M} UTC** par "
        "`outils/port-etat.py` — mesure sur la reference git ci-dessous, "
        "extraite par `git archive`, pas sur le dossier de travail. "
        "Ne pas editer a la main : relancer le script."
    )
    out.append("")
    out.append(f"- reference : `{args.ref}`")
    out.append(f"- commit : `{commit}`")
    out.append(f"- fichiers `.rs` sous `src/` : {fichiers}")
    out.append(f"- `pub mod` dans `src/lib.rs` : {pub_mod}")
    out.append(f"- `#[test]` : {tests}")
    out.append(
        f"- paquets Java couverts : {couverts}/{len(paquets)} "
        f"({len(partiels)} partiels, {len(absents)} absents)"
    )
    out.append("")
    out.append("## Paquets Java partiels et absents")
    out.append("")
    if absents or partiels:
        out.append("| paquet | lignes Java | classes citees |")
        out.append("|---|---|---|")
        for p in absents:
            out.append(f"| `{p['pkg']}` | {p['lines']} | 0/{p['classes']} |")
        for p in partiels:
            out.append(f"| `{p['pkg']}` | {p['lines']} | {p['hit']}/{p['classes']} |")
        out.append("")
    else:
        out.append("Aucun paquet partiel ou absent.")
        out.append("")
    out.append(
        "Rappel : « couvert » = au moins la moitie des noms de classes du paquet "
        "apparaissent comme identifiants dans le Rust mesure. C'est une presence "
        "de nom, pas une fidelite — un paquet porte sous un autre nom de module "
        "sort donc « absent » a tort."
    )
    out.append("")

    texte = "\n".join(out)
    print(texte, end="")
    if args.out:
        cible = Path(args.out)
        cible.write_text(texte, encoding="utf-8")
        print(f"ETAT ecrit dans {cible}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
