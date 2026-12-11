# Règles du port MineColonies → Horizon

Ta session doit démarrer dans le worktree du ticket, pas à la racine `/workspace`.
`.bureau/TICKET.md` est l'autorité ; `.bureau/base.json` donne la base, le module et le dossier
de cible. Si ces deux fichiers ne sont pas là, arrête et signale-le : tu es dans le mauvais dossier.

## Vérifier

- La commande exacte de ta porte est dans le ticket. Tu peux la lancer toi-même : son
  `CARGO_TARGET_DIR` t'est réservé et ne doit pas être changé.
- Un test rouge se tranche contre le Java ou la spec, jamais en réécrivant l'attente.
- Écris `.bureau/report.md` tôt et mets-le à jour. Tu peux écrire `report.md` et `questions.md`,
  jamais `TICKET.md`, `CARTE.md` ou `base.json`.

## Périmètre

- Tu ne modifies que les chemins listés dans « Ce que tu as le droit de toucher ».
- `.horizon/` est un lien partagé vers le SDK : lecture seule, jamais écrire dedans.
- La source Java de référence est `/workspace/minecolonies-src`, en lecture seule.
- Tu commites sur ta branche, tu ne pousses pas, tu ne changes pas de branche.

## État courant

- La seule source de code fusionné est `~/opencode-server/workspace/bureau-wt/port-horizon/_integration`
  (visible dans le conteneur sous `/workspace/bureau-wt/port-horizon/_integration`).
- `master` et le README racine sont historiques : ne les mesure pas pour écrire un ticket.
- `.bureau/CARTE.md` est la photo de ta base ; les vieux `ETAT.md` et `README.md` ne font pas foi.
- Un module compilé n'est pas un module branché : une promesse de câblage exige un appelant réel.
