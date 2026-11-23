# `compat_journeymap` — rapport de tranche

**Source mesurée** : `core/compatibility/journeymap/` — **13 fichiers, 2 552 lignes**
(`v5/` 923, `v6/` 1 003, deux `package-info` de 12 et 14, plus `JourneymapPlugin` v5 69 / v6 161).

| Fichier | Lignes | v5 = v6 ? |
| --- | --- | --- |
| `Journeymap.java` | 176 / 176 | oui, sauf `package` + 2 imports |
| `JourneymapOptions.java` | 165 / 165 | oui, sauf `package` + 1 import |
| `EventListener.java` | 183 / 102 | **non** : le radar est parti dans le plugin |
| `ColonyBorderMapping.java` | 476 / 475 | **non** : identité des overlays, `activeUIs`, `noText` |
| `ColonyDeathpoints.java` | 202 / 190 | **non** : le portillon, l'icône, la création |
| `JourneymapPlugin.java` | 69 / 161 | **non** : abonnement + radar |

Mesuré au `diff` **avant** d'écrire : quatre des six classes sont identiques aux imports près, donc
il y a **un** comportement à porter et **douze** divergences à nommer (`versions.rs`).

## Ce que le module livre

| Fichier | Question | Lignes de code |
| --- | --- | --- |
| `scan.rs` | quelles cellules sont regardées, dans quel ordre, ce qui arrête le regard | 198 |
| `overlay.rs` | ce qui est dessiné par polygone, sur quelle surface, de quelle couleur, et quand on jette tout | 413 |
| `deathpoints.rs` | quand une tombe a un point, qui a le droit de le voir, les six fins | 231 |
| `options.rs` | les 13 clés, leurs défauts, le refus d'un mot hors liste, et la clé que le host accepte | 468 |
| `versions.rs` | les 12 endroits où v5 et v6 se contredisent | 220 |
| `session.rs` | les six événements et ce qu'une dimension retient entre eux | 530 |
| `mod.rs` | la table des matières et le manifeste de provenance | 121 |
| **total** | | **2 182 lignes de production** (dont 836 de documentation, 1 346 de code) + **75 tests** |

Le brief demandait 600–900 lignes et 30 tests : **le dépassement est assumé et chiffré**. Il vient de
deux choses que la mission demande explicitement et qui coûtent — la machine d'état de `updatePending`
(cinq `|=` collants, un `dirty` qui ne se vide que si le joueur accepte le dessin) et les refus nommés,
qui sont une variante plus un test chacun. Aucun fichier ne dépasse le plafond de 3 000 lignes, et
aucun module n'est scindé pour la forme.

## La prémisse du brief, vérifiée — et corrigée

> « Aucune dépendance à JourneyMap n'est disponible dans le SDK. »

Vrai. Mais la suite, « le module porte ce qui est calculable », reposait sur « aucune primitive de
carte » — **faux tel quel**. La recherche est dans `MANQUANT.md` en tête. Ce que le SDK a réellement :

- `Hooks::minimap()` (`hooks/minimap.rs:7-12`), contrat `replace` : on **remplace** la minimap, on ne
  dessine pas dessus ;
- `Draw::quad` / `fill` / `text` / `gui_paint` (`host/draw.rs:39-83`) : de quoi peindre, si on peint
  soi-même ;
- `living_set_waypoint_style` (`host/living.rs:667-676`) : le style de barre de localisation **d'une
  entité**, pas un point à une position de bloc.

Donc : **des primitives de dessin, deux accroches de HUD, aucune surface de carte.** Un port peut
devenir une carte, il ne peut pas peindre sur celle d'un tiers. Ce qui manque est nommé un par un
(`MANQUANT.md` §1-9), avec la signature Java de chaque appel.

## Ce que le moteur Horizon dessine, et ce qui reste à brancher

**Calculé et testé ici (1 346 lignes de code, 75 tests) :**

- la géométrie du balayage : `range = max(max(render − 2, 2), maxColonySize)`
  (`ColonyBorderMapping.java:124`), la place de `(2r+1)²`, l'ordre `x` puis `z`, et les quatre arrêts
  (pas de monde, même chunk, dimension non chargée, chunk vide) ;
- la classification d'une cellule : vide (jamais interrogée sur son propriétaire), sans propriétaire
  (efface le chunk de **toutes** les colonies de **toutes** les dimensions, `:158`), possédée avec ou
  sans le chargement ;
- la machine d'état du dessin : les cinq `dirty |=`, le `dirty` qui ne se vide que dans les deux
  blocs `playerAccepts`, ce que produit chaque polygone (plein écran étiqueté, minimap sans texte,
  bande chargée en plein écran seulement), les couleurs (couleur d'équipe, bande chargée = la même
  intensifiée), le fond d'étiquette qui passe en gris clair sur un noir de colonie (`:341`) ;
- les points de mort : les trois refus (`ChunkNotLoaded` réessayable, `NotAGrave`, `NoGraveData`), les
  six fins et laquelle garde le cache, la permission (`MAP_DEATHS`) séparée du bord (`MAP_BORDER`) —
  un ami voit la forme de la colonie et jamais où ses citoyens sont morts ;
- les options : les 13 clés, leurs défauts avec leur ligne, le refus d'un mot hors liste avec la liste
  dans l'erreur, et **la clé que le host accepte** (`borderFullscreenStyle` n'est pas une clé valide :
  le charset du host est `a-z 0-9 _ - .`, `mod_settings.rs:172-179`) ;
- la session : `border.json` survit à une déconnexion, les tombes non ; le décodage des sept champs
  avec ses deux refus nommés (`MissingDimension`, `MissingId`) et les cinq défauts du codec.

**Reste à brancher chez le tiers (aucune ligne de code fictif) :** ajouter, retirer et lister des
overlays (aucun registre dans le SDK), la conversion ensemble de chunks → polygones à trous
(`PolygonHelper`, la seule géométrie non écrite), le stock de waypoints, le dossier de données par
dimension, la porte `playerAccepts`, et les quatre événements de carte. Détail et signatures :
`MANQUANT.md`.

## v5 contre v6 : ce qui change, et pourquoi

Une seule vérité dans le code, **v6 pour référence** (c'est la copie qui cible le pack
`journeymap.api.v2` et qui déclare une version d'API), avec trois écarts assumés — chacun visible dans
le code, pas seulement ici :

1. **le portillon des points de mort revient.** v6 a supprimé
   `playerAccepts(MOD_ID, DisplayType.Waypoint)` (`v5/ColonyDeathpoints.java:173`) alors que le chemin
   du bord garde le sien (`v6/ColonyBorderMapping.java:394`). Sans lui, on construit et on cache un
   waypoint que la carte n'affiche pas. Le port demande avant de construire.
2. **une bande est une valeur, pas un préfixe dans un id.** C'est le vrai bug de v6 : v5 nommait ses
   polygones (`"L_%s_%s"`) et `updateInfo` réétiquetait avec `getId().startsWith("L_")`
   (`v5/:349`) ; le constructeur v6 n'accepte plus d'id (`v6/:409`), donc `getId()` est fabriqué et
   **aucun overlay vivant ne peut commencer par `L_`** : la boucle de v6 (`:346-350`) prend toujours
   la branche « revendication », et l'étiquette de la bande chargée posée en `:455` est écrasée au
   prochain rafraîchissement de colonie. Le port ne porte pas d'id du tout :
   `overlay::Overlay::band`.
3. **un id de métier vide est refusé.** v5 fait `new ResourceLocation(jobId)` sans test
   (`v5/EventListener.java:118`) et le `DATA_JOB` d'un citoyen sans emploi est vide → exception à
   chaque frame ; v6 garde `jobId.isEmpty() ? null : …` (`v6/JourneymapPlugin.java:108`) et le port
   suit v6.

Les neuf autres divergences sont des renommages, des déplacements ou un compteur mort (`versions.rs`,
12 entrées, **trois** changent le comportement : l'id de métier vide, le waypoint qui perd `setEditable`,
la bande chargée qui ne peut plus être reconnue).

## Deux bugs trouvés dans le Java, non contournés en silence

1. **`ColonyBorderMapping.updateChunk` déréférence une vue de colonie qu'il n'a pas vérifiée**
   (`:170-171`) : `getColonyView` peut rendre `null` — un chunk encore marqué d'une colonie dont le
   client n'a pas reçu la vue — et Java lève une NPE dans un événement de chunk. Le port refuse la
   cellule et la compte (`Sweep::unresolved`).
2. **la boucle de réétiquetage de v6 est morte** (ci-dessus, écart 2). Ce n'est pas une divergence de
   style : c'est du code qui ne peut pas s'exécuter.

## Une quirk gardée, une corrigée

`lastPlayerChunk` démarre à `ChunkPos.ZERO` (`:42`) : un joueur qui se connecte déjà dans le chunk
`(0, 0)` ne reçoit **aucun** balayage tant qu'il n'en sort pas. Le port garde la règle (une comparaison
au dernier chunk) mais démarre à `None`, donc le premier balayage a lieu pour tout le monde. C'est dit
dans `scan.rs` et testé (`the_first_scan_always_happens_even_in_chunk_zero`).

## Non-répétition

`crate::compatibility::markers` portait déjà **ce qui est publié** : les ensembles de chunks, le
record de `border.json`, le waypoint de tombe, la décision de radar, les 13 options et leur ordre.
Ce module ne redéclare rien de tout ça : `Overlay` porte `BorderStyle`, `Key::sort_order` lit
`markers::SORT_ORDER`, `Key::default_value` recopie la chaîne de source des constantes `…_DEFAULT`, et
deux tests épinglent les tables l'une à l'autre (`the_table_is_the_one_the_marker_model_measured`,
`applying_the_thirteen_defaults_reproduces_marker_options_default`).

Le radar lui-même n'est pas retouché : `markers::radar` le porte, et v5/v6 ne divergent que sur son
emplacement — ce que `versions.rs` dit sans le réimplémenter.

## État de vérification

```
$ ssh deb '/home/zaccou/bin/port-check compat_journeymap'
test result: ok. 75 passed; 0 failed; 0 ignored; 0 measured; 9123 filtered out
port-check: VERT — tu peux terminer.
```

Le module compile **sans un seul avertissement** et ses **75 tests passent**. Pendant la session, la
crate entière a été bloquée deux fois par des erreurs d'autres agents
(`requestsystem_location::Refusal::NoInput`, `ui_window_05::ChatPriority::Chitchat`,
`interaction_registry/dispatch.rs`) : hors de ce dossier, non touchées (AGENTS.md, piège 1). Elles ont
disparu d'elles-mêmes quand leurs auteurs ont fini, et le vert ci-dessus est la mesure finale.

Quatre tests ont d'abord échoué, et **c'est le Java qui a tranché, pas le test réécrit pour passer** :

1. `range(250, 1)` attendait 250 : faux. `max(max(rd − 2, 2), maxColonySize)` vaut `max(248, 1)`,
   donc **248** — les deux termes ne s'additionnent pas (`ColonyBorderMapping.java:124`).
2. un `Tracker` neuf est **dirty au premier `refresh`** : ses trois styles valent `HIDDEN`
   (`:218-220`) et les options non, d'où `:382-384`. Le test attendait l'inverse ; la règle de
   `:381` (`chunks` vide ⇒ rien à tracer) se teste après ce premier passage, pas à la place.
3. `[40, 64, 0]` est dans le chunk **`(2, 0)`** et non `(2, 2)` : `x >> 4` et `z >> 4`, le `y` n'est
   pas une coordonnée de chunk.
4. `Behaviour` compte **trois** entrées et non deux : l'id de métier vide, la bande qui ne peut plus
   être reconnue, et le waypoint qui perd `setEditable`. Le rapport l'écrivait « deux » ; c'est la
   mesure qui a raison.
