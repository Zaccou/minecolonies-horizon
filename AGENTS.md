# Tu travailles dans un dossier isolé

Ce dossier est un `git worktree` : une copie de travail à toi, sur ta branche. Personne
d'autre n'écrit ici. En échange, tu n'écris **nulle part ailleurs**.

- Ta base : le commit `3538055c381b`. Ton travail = les commits que tu ajoutes après.
- Les fichiers autorisés sont listés dans `.bureau/TICKET.md`. Le reste est refusé.
- Tu commites sur ta branche, tu ne pousses jamais.
- Tu ne touches **jamais** au dossier `.git` (ni `.git/worktrees/`) : si git répond mal, tu l'écris
  dans `.bureau/questions.md` et tu termines. Réparer git n'est pas ton travail.
- La porte de vérification (`/home/zaccou/bin/hz-clone --path . test --lib -j 2 -- {module}`) tourne après toi : elle compile et lance les tests.
  Tu n'as pas à la lancer, et tu ne peux pas la contourner.
- Ton rapport va dans `.bureau/report.md`, tes questions dans `.bureau/questions.md`.
- les ressources partagées (.horizon) sont des liens vers le dépôt principal : tu les lis, tu ne les modifies pas.
