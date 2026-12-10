# Suite complète sur l'arbre fusionné — mesure du 10/12/2026 (T-0161)

- **Date** : 2026-12-10, début 23:31:19 +01:00, fin 23:33:56 +01:00 (horloge de l'hôte `deb`).
- **Commit de base** : `7d30c219b41769c606f4730d91fbac320f44961d` (HEAD du worktree au lancement ; aucun code modifié pour cette mesure).
- **Commande** (depuis le dossier de travail, SDK lié en `.horizon`, exécutée sur l'hôte) :

  ```
  flock -w 7200 /home/zaccou/.port-build.lock cargo test --lib -j 2
  ```

- **Résultat** (ligne recopiée telle quelle depuis la sortie) :

  ```
  test result: ok. 10226 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.58s
  ```

- **Verts / rouges / ignorés** : 10 226 passés, 0 échec, 1 ignoré (10 227 tests au total exécutés par le harnais).
- **Durée** : 2 min 37 s murales au total (`real 2m37,122s`, compilation comprise) ; le harnais de tests lui-même affiche `finished in 1.58s`. Code de sortie : 0.
- **Par rapport au 23/11** : la dernière suite entière publiée (SPEC.md) comptait 9 846 tests ; celle-ci en compte 10 227 exécutés (10 226 passés + 1 ignoré), soit +380 passés.

## Échecs

Aucun. La sortie ne contient ni `FAILED` ni section `failures:` (0 occurrence sur 10 467 lignes de log) ; il n'y a donc aucun nom complet, aucune première ligne d'erreur et aucun module en échec à rapporter.

## Test ignoré

- `compat::table::tests::the_whole_pack_gives_the_recorded_numbers` — module `compat::table` ; raison affichée : « reads all 9 515 blueprints; run with --ignored to re-derive the measurement ». Ignoré préexistant, non ajouté par ce ticket.

## Trace

Sortie complète conservée sur l'hôte dans `/tmp/suite-T0161.log` (10 467 lignes : compilation puis `test <nom> ... ok` ligne par ligne, ligne `test result:` à la ligne 10460 du log). Aucun test supprimé, aucun `#[ignore]` ajouté, aucun `cfg(test)` désactivé pour obtenir ce résultat : le seul fichier livré est le présent document.
