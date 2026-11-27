# Règles du port MineColonies → Horizon

Ce dépôt porte un mod Java (MineColonies, Minecraft 1.20.1) vers Horizon 26.3, en Rust.

## Tu peux et tu DOIS vérifier ton travail toi-même

Un wrapper existe sur l'hôte, appelable par SSH depuis ce conteneur :

```bash
ssh deb '/home/zaccou/bin/port-check <ton_module>'
```

Il compile le port, exécute les tests, et rend :

- **VERT** (code 0) → `port-check: VERT — tu peux terminer.`
- **ROUGE** (code 1) → les erreurs exactes, puis `tu ne peux pas terminer tant que ce n'est pas vert`.

**Tu n'as pas fini tant que ce n'est pas vert.** Boucle : corrige, relance, corrige, relance. Ne rends
jamais un rapport final sur du rouge — relis d'abord la sortie.

Un verrou global sérialise les compilations : si un autre agent compile, tu attends (jusqu'à 30 min).
C'est normal, ne contourne pas le verrou.

## Trois pièges de cette machine

1. **Les erreurs hors de ton dossier viennent d'autres agents.** Plusieurs écrivent en même temps :
   si la sortie cite `src/ai_gather/` et que tu travailles dans `src/widgets/`, ignore ces erreurs-là.
2. **N'écris que dans ton dossier.** Jamais `lib.rs`, `Cargo.toml`, `data/`, `assets/`, ni le dossier
   d'un autre agent. L'orchestrateur déclare les modules avant de te lancer.
3. **Le dépôt git a pour racine `workspace/`**, pas ce dossier : `git add -A` y avalerait tous les
   clones. Si tu commites, fais `git add port-minecolonies/src` et rien d'autre.

## Ce qui fait un bon portage ici

- **Chaque règle porte sa source Java** : `fichier.java:ligne` en commentaire au-dessus du code.
- **Aucune API inventée** : les types disponibles sont dans `.horizon/sdk/api/crates/`. Ce qui manque va
  dans `MANQUANT.md`, jamais dans du code fictif.
- **Pas de `unwrap()`** sur une donnée venue d'un fichier : un `Result` avec un refus nommé.
- **Un test qui échoue se tranche contre le Java**, jamais en réécrivant le test pour qu'il passe.
  Si l'attente du test est fausse, corrige-la en citant la ligne qui le prouve.
- **Le contenu se copie verbatim** ; il ne se réécrit pas. Vérifie par `diff` contre la source.

## Le projet

- Tests : `ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2'`
- État du port, mesures et pièges : `horizon-contribution` → `references/minecolonies-port.md`
- Publication : <https://github.com/Zaccou/minecolonies-horizon> (GPL-3.0)
