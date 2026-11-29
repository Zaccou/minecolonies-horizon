# `src/_audit` — la liste unique des demandes d'API de ce port

Ce dossier est le livrable du ticket **T-0009** (`audit: une seule liste de demandes d'API`).
Il ne contient pas de code : `src/lib.rs` ne le déclare pas, donc il n'entre pas dans la
compilation du port et n'ajoute aucun test.

- **`DEMANDES_API.md`** — la liste dédupliquée, classée par nombre de modules bloqués, avec pour
  chaque entrée le nom exact du type ou de la méthode voulue, la signature souhaitée et les modules
  qui en dépendent ; plus les demandes **retirées** (l'API existe déjà sous un autre nom) et celles
  qui ne sont **pas** des demandes à Horizon.
- La version de travail, lue par le répartiteur, est `.bureau/report.md` (identique, `NDLR` près).

## Ce qu'il ne faut pas y chercher

- **Ce n'est pas un inventaire de contenu.** Les ids de blocs et d'items Java absents du pack sont
  dans `INVENTAIRE_MANQUES.md` ; les recettes dans `MANQUANTS.md`. Un id manquant ne demande rien
  au moteur, un hook manquant si.
- **Ce n'est pas la liste des MANQUANT.md.** Il y en a 158, plus 90 `RAPPORT.md` ; ils totalisent
  43 344 lignes et 1 897 sections. La liste ramène ce volume à **27 demandes bloquantes**
  (28 entrées, le n° 24 « tick de colonie » étant hors liste car non bloquant).

## La mesure, si elle doit être refaite

```sh
find src -name MANQUANT.md | wc -l    # 158
find src -name RAPPORT.md  | wc -l    #  90
```

Chaque verdict s'appuie sur `.horizon/sdk/surface.json` (build `f1bb66f3`, hash `2569252f`) ou sur
un `fichier:ligne` de `.horizon/sdk/api/crates/`. Une demande n'est retenue que si **aucune**
primitive du SDK épinglé ne la sert : quand elle est servie sous un autre nom, elle part dans les
« retirées » avec la preuve, pour éviter de rouvrir en amont ce qui existe.
